use std::sync::Arc;
use std::time::Duration;

use tokio::net::TcpStream;
use tokio::sync::mpsc;

use super::conn::{DlFlow, PeerIn};
use super::peerwire::run_peer_loop;
use crate::bt::tracker::{
    announce_http, announce_udp, announce_ws, build_announce_json, build_answer_announce_json,
    classify_ws_message, AnnounceParams, PeerAddr, TrackerEvent, WsAnnounceResponse, WsInbound,
    WsOffer, WsSession, WsSignal,
};
use crate::bt::webrtc::{
    PendingOffer, RtcReady, SignalState, OFFERS_PER_ANNOUNCE, PENDING_OFFER_CAP,
};
use crate::bt::BtError;
use crate::engine::{BtTunables, EngineShared};
use crate::model::bt::{udp_host_port, PeerTransports, TrackerUrl};

pub(super) const FIRST_ANNOUNCE_DELAY: u64 = 2;

pub(super) struct AnnounceCtx {
    pub(super) infohash: [u8; 20],
    pub(super) peer_id: [u8; 20],
    pub(super) port: u16,
    pub(super) client: reqwest::Client,
    pub(super) numwant: u32,
    pub(super) live: Arc<std::sync::Mutex<LiveStats>>,
    pub(super) completed_notify: Arc<tokio::sync::Notify>,
    // 任务扩容（修改并发）触发的提前 re-announce（bug28③ 调优）
    pub(super) reannounce_notify: Arc<tokio::sync::Notify>,
    pub(super) backoff_start_secs: u64,
    pub(super) backoff_cap_secs: u64,
    pub(super) udp_base_timeout_secs: u64,
    pub(super) udp_retries: u32,
    pub(super) signals: Arc<std::sync::Mutex<SignalState>>,
    pub(super) rtc_tx: mpsc::Sender<RtcReady>,
    pub(super) transports: PeerTransports,
    pub(super) rtc_retry_base_secs: u64,
    pub(super) rtc_retry_cap_secs: u64,
    pub(super) udp_socks5: Option<libtorrent::proxy::Socks5Endpoint>,
}

#[derive(Default)]
pub(super) struct LiveStats {
    pub(super) uploaded: u64,
    pub(super) downloaded: u64,
    pub(super) left: u64,
    pub(super) completed: bool,
}

pub(super) enum TrackerReport {
    Peers {
        url: String,
        peers: Vec<PeerAddr>,
        complete: u32,
        incomplete: u32,
        interval_secs: u64,
    },
    Failed {
        url: String,
        retry_secs: u64,
    },
}

pub(super) fn spawn_tracker(
    url: TrackerUrl,
    ctx: AnnounceCtx,
    tx: mpsc::Sender<TrackerReport>,
) -> tokio::task::AbortHandle {
    tokio::spawn(async move {
        let mut delay = FIRST_ANNOUNCE_DELAY;
        let mut min_interval_secs: u32 = 0;
        let mut first = true;
        let mut completed_sent = false;
        let mut last_announce = tokio::time::Instant::now();
        let mut udp_chan: Option<libtorrent::proxy::UdpChannel> = None;
        loop {
            let wait = delay.max(min_interval_secs as u64);
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(wait)) => {}
                _ = ctx.completed_notify.notified() => {}
                _ = ctx.reannounce_notify.notified() => {
                    // 扩容触发的提前 announce（bug28③）：尊重 tracker min_interval，
                    // 未到最早许可时刻则补足剩余等待后再发。
                    let wait_more = u64::from(min_interval_secs)
                        .saturating_sub(last_announce.elapsed().as_secs());
                    if wait_more > 0 {
                        tokio::time::sleep(Duration::from_secs(wait_more)).await;
                    }
                }
            }
            let first_now = first;
            first = false;
            let (up, down, left, ev) = {
                let st = ctx.live.lock().expect("live stats 锁");
                if st.completed && !completed_sent {
                    completed_sent = true;
                    (
                        st.uploaded,
                        st.downloaded,
                        st.left,
                        Some(TrackerEvent::Completed),
                    )
                } else if first_now {
                    (
                        st.uploaded,
                        st.downloaded,
                        st.left,
                        Some(TrackerEvent::Started),
                    )
                } else {
                    (st.uploaded, st.downloaded, st.left, None)
                }
            };
            let params = AnnounceParams {
                infohash: ctx.infohash,
                peer_id: ctx.peer_id,
                port: ctx.port,
                uploaded: up,
                downloaded: down,
                left,
                event: ev,
                numwant: ctx.numwant,
            };
            last_announce = tokio::time::Instant::now();
            let res: Result<crate::bt::tracker::TrackerResponse, BtError> = match &url {
                TrackerUrl::Http(u) => announce_http(u, &params, &ctx.client).await,
                TrackerUrl::Ws(u) => {
                    // 持久会话：连接保持打开、推送即时处理；会话结束（断开/
                    // 被拒）返回后由统一失败路径退避重连。
                    let _ = ws_tracker_session(u, &ctx, &tx).await;
                    Err(BtError::Tracker("ws tracker 会话结束".into()))
                }
                TrackerUrl::Udp(u) => {
                    let Some((host, port)) = udp_host_port(u) else {
                        break;
                    };
                    if udp_chan.is_none() {
                        udp_chan = match ctx.udp_socks5.as_ref() {
                            Some(px) => libtorrent::proxy::UdpChannel::via_socks5(px).await,
                            None => libtorrent::proxy::UdpChannel::bind_direct("0.0.0.0:0").await,
                        }
                        .ok();
                    }
                    let res = match udp_chan.as_ref() {
                        Some(chan) => {
                            announce_udp(
                                chan,
                                &host,
                                port,
                                &params,
                                ctx.udp_base_timeout_secs,
                                ctx.udp_retries,
                            )
                            .await
                        }
                        None => Err(BtError::Io("UDP 通道未建立".into())),
                    };
                    if matches!(res, Err(BtError::Io(_))) {
                        udp_chan = None;
                    }
                    res
                }
            };
            match res {
                Ok(resp) => {
                    min_interval_secs = resp.min_interval.unwrap_or(0);
                    delay = resp.interval.max(1) as u64;
                    let _ = tx
                        .send(TrackerReport::Peers {
                            url: announce_url(&url),
                            peers: resp.peers,
                            complete: resp.complete,
                            incomplete: resp.incomplete,
                            interval_secs: delay,
                        })
                        .await;
                }
                Err(e) => {
                    let _ = e;
                    delay = delay
                        .saturating_mul(2)
                        .clamp(ctx.backoff_start_secs, ctx.backoff_cap_secs);
                    let _ = tx
                        .send(TrackerReport::Failed {
                            url: announce_url(&url),
                            retry_secs: delay,
                        })
                        .await;
                }
            }
        }
    })
    .abort_handle()
}

pub(super) fn start_tracker_pool(
    trackers: &[TrackerUrl],
    infohash: [u8; 20],
    alt_infohash: Option<[u8; 20]>,
    peer_id: [u8; 20],
    port: u16,
    client: reqwest::Client,
    tun: &BtTunables,
    live: &Arc<std::sync::Mutex<LiveStats>>,
    tr_tx: &mpsc::Sender<TrackerReport>,
    signals: &Arc<std::sync::Mutex<SignalState>>,
    rtc_tx: &mpsc::Sender<RtcReady>,
    reannounce_notify: &Arc<tokio::sync::Notify>,
    udp_socks5: Option<libtorrent::proxy::Socks5Endpoint>,
) -> (Vec<Arc<tokio::sync::Notify>>, Vec<tokio::task::AbortHandle>) {
    let mut notifies = Vec::with_capacity(trackers.len());
    let mut handles = Vec::with_capacity(trackers.len());
    for url in trackers {
        let completed_notify = Arc::new(tokio::sync::Notify::new());
        let ctx = AnnounceCtx {
            infohash,
            peer_id,
            port,
            client: client.clone(),
            numwant: tun.tracker_numwant,
            live: live.clone(),
            completed_notify: completed_notify.clone(),
            reannounce_notify: Arc::clone(reannounce_notify),
            backoff_start_secs: tun.tracker_backoff_start_secs,
            backoff_cap_secs: tun.tracker_backoff_cap_secs,
            udp_base_timeout_secs: tun.udp_base_timeout_secs,
            udp_retries: tun.udp_retries,
            signals: Arc::clone(signals),
            rtc_tx: rtc_tx.clone(),
            transports: tun.transports,
            rtc_retry_base_secs: tun.peer_retry_base_secs,
            rtc_retry_cap_secs: tun.peer_retry_cap_secs,
            udp_socks5: udp_socks5.clone(),
        };
        handles.push(spawn_tracker(url.clone(), ctx, tr_tx.clone()));
        if let Some(v2ih) = alt_infohash {
            let ctx_v2 = AnnounceCtx {
                infohash: v2ih,
                peer_id,
                port,
                client: client.clone(),
                numwant: tun.tracker_numwant,
                live: live.clone(),
                completed_notify: completed_notify.clone(),
                reannounce_notify: Arc::clone(reannounce_notify),
                backoff_start_secs: tun.tracker_backoff_start_secs,
                backoff_cap_secs: tun.tracker_backoff_cap_secs,
                udp_base_timeout_secs: tun.udp_base_timeout_secs,
                udp_retries: tun.udp_retries,
                signals: Arc::clone(signals),
                rtc_tx: rtc_tx.clone(),
                transports: tun.transports,
                rtc_retry_base_secs: tun.peer_retry_base_secs,
                rtc_retry_cap_secs: tun.peer_retry_cap_secs,
                udp_socks5: udp_socks5.clone(),
            };
            handles.push(spawn_tracker(url.clone(), ctx_v2, tr_tx.clone()));
        }
        notifies.push(completed_notify);
    }
    (notifies, handles)
}

pub(super) fn spawn_stopped_announce(
    trackers: &[TrackerUrl],
    spec: &crate::engine::BtSpec,
    peer_id: &[u8; 20],
    port: u16,
    shared: &Arc<EngineShared>,
    uploaded: u64,
    downloaded: u64,
    left: u64,
) {
    let client = shared.bt_tracker_client(spec.proxy_endpoint.as_ref());
    let udp_socks5 = crate::engine::bt_socks5_endpoint(spec.proxy_endpoint.as_ref());
    let urls = trackers.to_vec();
    let pid = *peer_id;
    let udp_base = spec.tunables.udp_base_timeout_secs;
    let udp_retries = spec.tunables.udp_retries;
    let mut ihs = vec![spec.meta.infohash];
    if let Some(v2) = spec.meta.infohash_v2 {
        let mut t = [0u8; 20];
        t.copy_from_slice(&v2[..20]);
        ihs.push(t);
    }
    tokio::spawn(async move {
        for url in urls {
            for ih in &ihs {
                let params = AnnounceParams {
                    infohash: *ih,
                    peer_id: pid,
                    port,
                    uploaded,
                    downloaded,
                    left,
                    event: Some(TrackerEvent::Stopped),
                    numwant: 0,
                };
                match &url {
                    TrackerUrl::Http(u) => {
                        let _ = announce_http(u, &params, &client).await;
                    }
                    TrackerUrl::Ws(u) => {
                        let _ = announce_ws(u, &params, &[], None).await;
                    }
                    TrackerUrl::Udp(u) => {
                        if let Some((host, p)) = udp_host_port(u) {
                            let chan = match udp_socks5.as_ref() {
                                Some(px) => libtorrent::proxy::UdpChannel::via_socks5(px).await,
                                None => {
                                    libtorrent::proxy::UdpChannel::bind_direct("0.0.0.0:0").await
                                }
                            };
                            if let Ok(ref chan) = chan {
                                let _ =
                                    announce_udp(chan, &host, p, &params, udp_base, udp_retries)
                                        .await;
                            }
                        }
                    }
                }
            }
        }
    });
}

pub(super) fn live_snapshot(live: &std::sync::Mutex<LiveStats>) -> (u64, u64, u64) {
    let st = live.lock().expect("live stats 锁");
    (st.uploaded, st.downloaded, st.left)
}

pub(super) const DEFAULT_WS_ANNOUNCE_INTERVAL_SECS: u64 = 30;

/// ws tracker 持久会话（真实 WebTorrent 语义）：连接保持打开，announce 周期
/// 重发（interval 由服务器给出），offer/answer 推送即时处理。返回 Err 表示
/// 会话结束（断开/被拒），由外层退避后重连。
pub(super) async fn ws_tracker_session(
    url: &str,
    ctx: &AnnounceCtx,
    tx: &mpsc::Sender<TrackerReport>,
) -> Result<(), BtError> {
    let mut sess = tokio::time::timeout(
        Duration::from_secs(crate::bt::tracker::WS_CONNECT_TIMEOUT_SECS),
        WsSession::connect(url),
    )
    .await
    .map_err(|_| BtError::Tracker("ws tracker 连接超时".into()))??;
    let url_owned = TrackerUrl::Ws(url.to_string());
    let mut interval_secs: u64 = DEFAULT_WS_ANNOUNCE_INTERVAL_SECS;
    let mut min_interval_secs: u64 = 0;
    let mut first = true;
    let mut completed_sent = false;
    loop {
        let ev = {
            let st = ctx.live.lock().expect("live stats 锁");
            if st.completed && !completed_sent {
                completed_sent = true;
                Some(TrackerEvent::Completed)
            } else if first {
                Some(TrackerEvent::Started)
            } else {
                None
            }
        };
        first = false;
        let (up, down, left) = {
            let st = ctx.live.lock().expect("live stats 锁");
            (st.uploaded, st.downloaded, st.left)
        };
        let params = AnnounceParams {
            infohash: ctx.infohash,
            peer_id: ctx.peer_id,
            port: ctx.port,
            uploaded: up,
            downloaded: down,
            left,
            event: ev,
            numwant: ctx.numwant,
        };
        // completed 不携带 offers（webtorrent 口径）；started/周期性 announce 携带
        let offers = if ev == Some(TrackerEvent::Completed) {
            Vec::new()
        } else {
            ws_prepare_offers(ctx).await
        };
        sess.send_json(&build_announce_json(&params, &offers, None))
            .await?;
        let last_announce = tokio::time::Instant::now();
        let mut next_announce = last_announce + Duration::from_secs(interval_secs);
        loop {
            let wait = next_announce.saturating_duration_since(tokio::time::Instant::now());
            tokio::select! {
                _ = ctx.completed_notify.notified() => {
                    if !completed_sent {
                        completed_sent = true;
                        let (up, down, left) = {
                            let st = ctx.live.lock().expect("live stats 锁");
                            (st.uploaded, st.downloaded, st.left)
                        };
                        let p = AnnounceParams {
                            event: Some(TrackerEvent::Completed),
                            uploaded: up,
                            downloaded: down,
                            left,
                            ..params
                        };
                        sess.send_json(&build_announce_json(&p, &[], None)).await?;
                    }
                    next_announce =
                        tokio::time::Instant::now() + Duration::from_secs(interval_secs);
                }
                _ = ctx.reannounce_notify.notified() => {
                    // 扩容触发的提前 announce（携带新 offers，bug28③）：尊重
                    // min_interval，未到最早许可时刻则补足剩余等待后重发。
                    let wait_more =
                        min_interval_secs.saturating_sub(last_announce.elapsed().as_secs());
                    if wait_more > 0 {
                        tokio::time::sleep(Duration::from_secs(wait_more)).await;
                    }
                    break;
                }
                inbound = sess.recv_json(wait) => match inbound {
                    Err(e) => return Err(e),
                    Ok(None) => break,
                    Ok(Some(v)) => match classify_ws_message(&v) {
                        WsInbound::Failure(fr) => {
                            return Err(BtError::Tracker(format!("tracker 拒绝：{fr}")));
                        }
                        WsInbound::Response(r) => {
                            if r.interval > 0 {
                                interval_secs = u64::from(r.interval);
                            }
                            min_interval_secs = u64::from(r.min_interval.unwrap_or(0));
                            let _ = tx
                                .send(TrackerReport::Peers {
                                    url: announce_url(&url_owned),
                                    peers: r.peers.clone(),
                                    complete: r.complete,
                                    incomplete: r.incomplete,
                                    interval_secs,
                                })
                                .await;
                            ws_process_response(ctx, &mut sess, &r).await;
                            next_announce = tokio::time::Instant::now()
                                + Duration::from_secs(interval_secs);
                        }
                        WsInbound::Offer(sig) => {
                            ws_handle_offer(ctx, &mut sess, &sig).await;
                        }
                        WsInbound::Answer(sig) => {
                            ws_handle_answer(ctx, &sig).await;
                        }
                        WsInbound::Other => {}
                    },
                },
            }
        }
    }
}

/// 组装本轮 announce 携带的 offers：已知 swarm peer（响应含 peer_id 列表，
/// 如 harness/mini tracker 场景）按角色分工定向发；swarm 未知（真实 tracker
/// 不返回 peers 列表）则盲发，由 tracker 抽样转发。
pub(super) async fn ws_prepare_offers(ctx: &AnnounceCtx) -> Vec<WsOffer> {
    if !ctx.transports.webrtc {
        return Vec::new();
    }
    {
        let mut st = ctx.signals.lock().expect("signals 锁");
        st.prune_expired();
    }
    let targets = {
        let st = ctx.signals.lock().expect("signals 锁");
        st.plan_offer_targets(
            &ctx.peer_id,
            OFFERS_PER_ANNOUNCE,
            ctx.rtc_retry_base_secs,
            ctx.rtc_retry_cap_secs,
        )
    };
    let blind = {
        let st = ctx.signals.lock().expect("signals 锁");
        st.swarm_peers.is_empty()
    };
    let mut offers = Vec::new();
    for target in targets {
        let pc = match crate::bt::webrtc::new_peer_connection().await {
            Ok(pc) => pc,
            Err(_) => {
                ctx.signals
                    .lock()
                    .expect("signals 锁")
                    .mark_peer_fail(&target);
                continue;
            }
        };
        match crate::bt::webrtc::create_data_channel_offer(
            &pc,
            &ctx.peer_id,
            Some(target),
            ctx.rtc_tx.clone(),
        )
        .await
        {
            Ok(bundle) => {
                let accepted = {
                    let mut st = ctx.signals.lock().expect("signals 锁");
                    let ok =
                        st.pending_offers.len() < PENDING_OFFER_CAP && !st.is_busy_with(&target);
                    if ok {
                        st.pending_offers.insert(
                            bundle.offer_id.clone(),
                            PendingOffer {
                                to_peer_id: target,
                                pc: Arc::clone(&bundle.pc),
                                answered: false,
                                created: std::time::Instant::now(),
                                remote_slot: Arc::clone(&bundle.remote_slot),
                            },
                        );
                        st.pcs.push(Arc::clone(&bundle.pc));
                    }
                    ok
                };
                if accepted {
                    offers.push(WsOffer {
                        offer_id: bundle.offer_id,
                        sdp: bundle.sdp,
                        to_peer_id: target,
                    });
                } else {
                    let _ = bundle.pc.close().await;
                }
            }
            Err(_) => {
                let _ = pc.close().await;
                ctx.signals
                    .lock()
                    .expect("signals 锁")
                    .mark_peer_fail(&target);
            }
        }
    }
    if blind {
        while offers.len() < OFFERS_PER_ANNOUNCE {
            let room = {
                let st = ctx.signals.lock().expect("signals 锁");
                st.pending_offers.len() < PENDING_OFFER_CAP
            };
            if !room {
                break;
            }
            let pc = match crate::bt::webrtc::new_peer_connection().await {
                Ok(pc) => pc,
                Err(_) => break,
            };
            match crate::bt::webrtc::create_data_channel_offer(
                &pc,
                &ctx.peer_id,
                None,
                ctx.rtc_tx.clone(),
            )
            .await
            {
                Ok(bundle) => {
                    let accepted = {
                        let mut st = ctx.signals.lock().expect("signals 锁");
                        let ok = st.pending_offers.len() < PENDING_OFFER_CAP;
                        if ok {
                            st.pending_offers.insert(
                                bundle.offer_id.clone(),
                                PendingOffer {
                                    to_peer_id: [0u8; 20],
                                    pc: Arc::clone(&bundle.pc),
                                    answered: false,
                                    created: std::time::Instant::now(),
                                    remote_slot: Arc::clone(&bundle.remote_slot),
                                },
                            );
                            st.pcs.push(Arc::clone(&bundle.pc));
                        }
                        ok
                    };
                    if accepted {
                        offers.push(WsOffer {
                            offer_id: bundle.offer_id,
                            sdp: bundle.sdp,
                            to_peer_id: [0u8; 20],
                        });
                    } else {
                        let _ = bundle.pc.close().await;
                        break;
                    }
                }
                Err(_) => {
                    let _ = pc.close().await;
                    break;
                }
            }
        }
    }
    offers
}

/// 处理收到的 offer：建立 answer 并沿会话 socket 立即回发
/// （真实服务器对 answer 类 announce 不回响应，不能等待）。
pub(super) async fn ws_handle_offer(ctx: &AnnounceCtx, sess: &mut WsSession, sig: &WsSignal) {
    if !ctx.transports.webrtc {
        return;
    }
    let busy = ctx
        .signals
        .lock()
        .expect("signals 锁")
        .is_busy_with(&sig.peer_id);
    if busy || sig.peer_id == ctx.peer_id {
        return;
    }
    match crate::bt::webrtc::create_data_channel_answer(sig, ctx.rtc_tx.clone()).await {
        Ok((pc, ans)) => {
            {
                let mut st = ctx.signals.lock().expect("signals 锁");
                st.pcs.push(Arc::clone(&pc));
            }
            let body = build_answer_announce_json(&ctx.infohash, &ctx.peer_id, &ans);
            if sess.send_json(&body).await.is_err() {
                ctx.signals
                    .lock()
                    .expect("signals 锁")
                    .mark_peer_fail(&sig.peer_id);
            }
        }
        Err(_) => {
            ctx.signals
                .lock()
                .expect("signals 锁")
                .mark_peer_fail(&sig.peer_id);
        }
    }
}

/// 处理收到的 answer：匹配 pending offer，接受后回填远端真实 peer_id
/// （盲 offer 发出时对端身份未知，answer 推送携带真实 id）。
pub(super) async fn ws_handle_answer(ctx: &AnnounceCtx, sig: &WsSignal) {
    let entry = ctx
        .signals
        .lock()
        .expect("signals 锁")
        .pending_offers
        .remove(&sig.offer_id);
    let Some(po) = entry else { return };
    match crate::bt::webrtc::accept_answer(&po.pc, sig).await {
        Ok(()) => {
            if let Ok(mut slot) = po.remote_slot.lock() {
                *slot = Some(sig.peer_id);
            }
            let mut st = ctx.signals.lock().expect("signals 锁");
            st.pending_offers.insert(
                sig.offer_id.clone(),
                PendingOffer {
                    to_peer_id: sig.peer_id,
                    pc: Arc::clone(&po.pc),
                    answered: true,
                    created: po.created,
                    remote_slot: Arc::clone(&po.remote_slot),
                },
            );
        }
        Err(_) => {
            let pc = Arc::clone(&po.pc);
            tokio::spawn(async move {
                let _ = pc.close().await;
            });
            ctx.signals
                .lock()
                .expect("signals 锁")
                .mark_peer_fail(&sig.peer_id);
        }
    }
}

/// 处理 announce 响应：注册 swarm peers + 处理捎带数组（harness/mini tracker
/// 契约；真实 tracker 的响应不含这些字段，推送走会话循环的 Offer/Answer 分支）。
pub(super) async fn ws_process_response(
    ctx: &AnnounceCtx,
    sess: &mut WsSession,
    resp: &WsAnnounceResponse,
) {
    {
        let mut st = ctx.signals.lock().expect("signals 锁");
        for pid in &resp.peer_ids {
            st.swarm_peers.insert(*pid);
        }
        st.swarm_peers.remove(&ctx.peer_id);
    }
    if !ctx.transports.webrtc {
        return;
    }
    for a in &resp.answers {
        ws_handle_answer(ctx, a).await;
    }
    for sig in &resp.offers_to_answer {
        ws_handle_offer(ctx, sess, sig).await;
    }
}

pub(super) fn spawn_outgoing_peer(
    conn_id: usize,
    p: PeerAddr,
    supports_utp: bool,
    spec: &crate::engine::BtSpec,
    peer_id: &[u8; 20],
    shared: &crate::engine::EngineShared,
    tx: mpsc::Sender<(usize, PeerIn)>,
    dl_flow: Arc<DlFlow>,
) {
    let meta = spec.meta.clone();
    let pid = *peer_id;
    let connect_timeout = spec.tunables.connect_timeout_secs;
    let handshake_timeout = spec.tunables.handshake_timeout_secs;
    let socks5 = crate::engine::bt_socks5_endpoint(spec.proxy_endpoint.as_ref());
    let utp_hub = if supports_utp
        && spec
            .tunables
            .transports
            .allows(libtorrent::model::PeerTransport::Utp)
        && socks5.is_none()
    {
        shared.utp_hub()
    } else {
        None
    };
    let has_v2 = meta.infohash_v2.is_some();
    let v2_dial = has_v2 && shared.peer_supports_v2(p.ip, p.port);
    let dial = super::peerwire::PeerDial {
        infohash: match (v2_dial, meta.infohash_v2) {
            (true, Some(v2)) => {
                let mut t = [0u8; 20];
                t.copy_from_slice(&v2[..20]);
                t
            }
            _ => meta.infohash,
        },
        alt: None,
        v2_upgrade: has_v2 && !v2_dial,
        v2: v2_dial || meta.meta_version == libtorrent::metainfo::MetaVersion::V2,
    };
    tokio::spawn(async move {
        let addr = format!("{}:{}", p.ip, p.port);
        if let Some(hub) = utp_hub {
            let dst = std::net::SocketAddr::new(p.ip, p.port);
            if let Ok(Ok(stream)) =
                tokio::time::timeout(Duration::from_secs(4), hub.connect(dst)).await
            {
                run_peer_loop(
                    conn_id,
                    stream,
                    dial,
                    &pid,
                    handshake_timeout,
                    true,
                    true,
                    tx,
                    dl_flow,
                )
                .await;
                return;
            }
        }
        let sock = match socks5.as_ref() {
            Some(px) => {
                match tokio::time::timeout(
                    Duration::from_secs(connect_timeout),
                    libtorrent::proxy::connect_tunnel(
                        &p.ip.to_string(),
                        p.port,
                        px,
                        connect_timeout,
                    ),
                )
                .await
                {
                    Ok(Ok(s)) => s,
                    _ => {
                        let _ = tx
                            .send((
                                conn_id,
                                PeerIn::Closed {
                                    reason: "连接失败".into(),
                                },
                            ))
                            .await;
                        return;
                    }
                }
            }
            None => {
                match tokio::time::timeout(
                    Duration::from_secs(connect_timeout),
                    TcpStream::connect(&addr),
                )
                .await
                {
                    Ok(Ok(s)) => s,
                    _ => {
                        let _ = tx
                            .send((
                                conn_id,
                                PeerIn::Closed {
                                    reason: "连接失败".into(),
                                },
                            ))
                            .await;
                        return;
                    }
                }
            }
        };
        let _ = sock.set_nodelay(true);
        run_peer_loop(
            conn_id,
            sock,
            dial,
            &pid,
            handshake_timeout,
            true,
            false,
            tx,
            dl_flow,
        )
        .await;
    });
}

pub(super) fn spawn_incoming_peer<S>(
    conn_id: usize,
    sock: S,
    addr: std::net::SocketAddr,
    spec: &crate::engine::BtSpec,
    peer_id: &[u8; 20],
    tx: mpsc::Sender<(usize, PeerIn)>,
    dl_flow: Arc<DlFlow>,
) where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static,
{
    let meta = spec.meta.clone();
    let pid = *peer_id;
    let hs_timeout = spec.tunables.handshake_timeout_secs;
    let alt = meta.infohash_v2.map(|v2| {
        let mut t = [0u8; 20];
        t.copy_from_slice(&v2[..20]);
        t
    });
    let dial = super::peerwire::PeerDial {
        infohash: meta.infohash,
        alt,
        v2_upgrade: false,
        v2: false,
    };
    tokio::spawn(async move {
        run_peer_loop(
            conn_id, sock, dial, &pid, hs_timeout, false, false, tx, dl_flow,
        )
        .await;
        let _ = addr;
    });
}

pub(super) fn announce_url(u: &TrackerUrl) -> String {
    match u {
        TrackerUrl::Http(s) => s.clone(),
        TrackerUrl::Ws(s) => s.clone(),
        TrackerUrl::Udp(s) => s.clone(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::net::IpAddr;

    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    use super::super::conn::{new_conn_stat, ConnStat, PeerCandidate, PeerSources};
    use super::super::pieceio::fill_peer_slots;
    use super::super::tests::*;
    use super::*;
    use crate::engine::Throttle;
    use crate::model::BtFile;

    /// 本地 ws announce 计数服务器：每收到一条 announce 回一条响应
    /// （interval/min interval 可配），返回 ws:// 地址供会话连接。
    pub(crate) async fn ws_announce_counter_server(
        count: Arc<std::sync::atomic::AtomicUsize>,
        interval: u32,
        min_interval: u32,
    ) -> String {
        use futures::{SinkExt, StreamExt};
        use tokio_tungstenite::tungstenite::Message;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let Ok((sock, _)) = listener.accept().await else {
                return;
            };
            let Ok(mut ws) = tokio_tungstenite::accept_async(sock).await else {
                return;
            };
            while let Some(Ok(msg)) = ws.next().await {
                let Message::Text(t) = msg else {
                    continue;
                };
                let Ok(req) = serde_json::from_str::<serde_json::Value>(&t) else {
                    continue;
                };
                if req.get("action").and_then(|v| v.as_str()) != Some("announce") {
                    continue;
                }
                count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let resp = serde_json::json!({
                    "action": "announce",
                    "info_hash": req["info_hash"],
                    "interval": interval,
                    "min interval": min_interval,
                    "complete": 1,
                    "incomplete": 0,
                    "peers": []
                });
                if ws.send(Message::Text(resp.to_string())).await.is_err() {
                    break;
                }
            }
        });
        format!("ws://{addr}/announce")
    }

    pub(crate) fn ws_test_ctx(reannounce: Arc<tokio::sync::Notify>) -> AnnounceCtx {
        AnnounceCtx {
            infohash: [7u8; 20],
            peer_id: [8u8; 20],
            port: 6881,
            client: reqwest::Client::new(),
            numwant: 50,
            live: Arc::new(std::sync::Mutex::new(LiveStats::default())),
            completed_notify: Arc::new(tokio::sync::Notify::new()),
            reannounce_notify: reannounce,
            backoff_start_secs: 8,
            backoff_cap_secs: 60,
            udp_base_timeout_secs: 2,
            udp_retries: 2,
            signals: Arc::new(std::sync::Mutex::new(SignalState::default())),
            rtc_tx: mpsc::channel(4).0,
            transports: PeerTransports {
                tcp: true,
                utp: false,
                webrtc: false,
            },
            rtc_retry_base_secs: 5,
            rtc_retry_cap_secs: 60,
            udp_socks5: None,
        }
    }

    pub(crate) async fn wait_announce_count(count: &Arc<std::sync::atomic::AtomicUsize>, n: usize) {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        while count.load(std::sync::atomic::Ordering::SeqCst) < n {
            assert!(
                tokio::time::Instant::now() < deadline,
                "announce 计数未达 {n}"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    #[tokio::test]
    pub(crate) async fn ws_tracker_session_reannounces_immediately_on_grow_notify() {
        // bug28③：扩容触发 reannounce_notify → ws 会话不等 interval（120s），
        // 立即重发 announce（携带新 offers 重连 shed 的 peer）。
        let count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let url = ws_announce_counter_server(count.clone(), 120, 0).await;
        let reannounce = Arc::new(tokio::sync::Notify::new());
        let sess = {
            let reannounce = Arc::clone(&reannounce);
            tokio::spawn(async move {
                let ctx = ws_test_ctx(reannounce);
                let (tx, _rx) = mpsc::channel::<TrackerReport>(32);
                let _ = ws_tracker_session(&url, &ctx, &tx).await;
            })
        };
        wait_announce_count(&count, 1).await;
        let t1 = tokio::time::Instant::now();
        reannounce.notify_waiters();
        wait_announce_count(&count, 2).await;
        assert!(
            t1.elapsed() < Duration::from_secs(4),
            "notify 后应立即 re-announce，实际 {:?}",
            t1.elapsed()
        );
        sess.abort();
    }

    #[tokio::test]
    pub(crate) async fn ws_tracker_session_reannounce_respects_min_interval() {
        // min_interval=60：即使收到 notify，也不得早于 min_interval 提前 announce。
        let count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let url = ws_announce_counter_server(count.clone(), 120, 60).await;
        let reannounce = Arc::new(tokio::sync::Notify::new());
        let sess = {
            let reannounce = Arc::clone(&reannounce);
            tokio::spawn(async move {
                let ctx = ws_test_ctx(reannounce);
                let (tx, _rx) = mpsc::channel::<TrackerReport>(32);
                let _ = ws_tracker_session(&url, &ctx, &tx).await;
            })
        };
        wait_announce_count(&count, 1).await;
        reannounce.notify_waiters();
        tokio::time::sleep(Duration::from_millis(2500)).await;
        assert_eq!(
            count.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "min_interval 未到不得提前 announce"
        );
        sess.abort();
    }

    #[tokio::test]
    pub(crate) async fn fill_peer_slots_redials_immediately_when_no_connections() {
        let spec = spec_for_fill_test(4);
        let shared = shared_for_fill_test();
        let (tx, mut rx) = mpsc::channel(8);
        let peer_id = [0u8; 20];
        let dl_flow = std::sync::Arc::new(DlFlow {
            global: std::sync::Arc::new(Throttle::new(0)),
            task: std::sync::Arc::new(Throttle::new(0)),
        });
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        let mut candidates: HashMap<(IpAddr, u16), PeerCandidate> = HashMap::new();
        candidates.insert(
            ("10.0.0.9".parse().unwrap(), 51413),
            PeerCandidate {
                fails: 5,
                last_try: Some(std::time::Instant::now() - Duration::from_millis(1100)),
                sources: PeerSources::TRACKER,
                supports_holepunch: false,
                supports_utp: false,
            },
        );
        let mut next_conn = 0usize;
        fill_peer_slots(
            &spec,
            &peer_id,
            &tx,
            &shared,
            &mut conns,
            &mut candidates,
            &mut next_conn,
            &dl_flow,
        );
        assert_eq!(
            conns.len(),
            1,
            "零连接紧急重拨：深退避候选在 1s 后立即拨出（非紧急口径需 120s）"
        );
        let _ = rx.try_recv();
    }

    #[tokio::test]
    pub(crate) async fn fill_peer_slots_respects_cooldown_when_connections_remain() {
        let spec = spec_for_fill_test(4);
        let shared = shared_for_fill_test();
        let (tx, mut rx) = mpsc::channel(8);
        let peer_id = [0u8; 20];
        let dl_flow = std::sync::Arc::new(DlFlow {
            global: std::sync::Arc::new(Throttle::new(0)),
            task: std::sync::Arc::new(Throttle::new(0)),
        });
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(7, new_conn_stat("10.0.0.1:51413".into()));
        let mut candidates: HashMap<(IpAddr, u16), PeerCandidate> = HashMap::new();
        candidates.insert(
            ("10.0.0.9".parse().unwrap(), 51413),
            PeerCandidate {
                fails: 5,
                last_try: Some(std::time::Instant::now()),
                sources: PeerSources::TRACKER,
                supports_holepunch: false,
                supports_utp: false,
            },
        );
        let mut next_conn = 0usize;
        fill_peer_slots(
            &spec,
            &peer_id,
            &tx,
            &shared,
            &mut conns,
            &mut candidates,
            &mut next_conn,
            &dl_flow,
        );
        assert_eq!(
            conns.len(),
            1,
            "仍有连接时保持退避节奏，不因紧急口径提前重拨"
        );
        let _ = rx.try_recv();
    }

    #[tokio::test]
    pub(crate) async fn fill_peer_slots_dials_same_ip_different_endpoint() {
        let spec = spec_for_fill_test(4);
        let shared = shared_for_fill_test();
        let (tx, mut rx) = mpsc::channel(8);
        let peer_id = [0u8; 20];
        let dl_flow = std::sync::Arc::new(DlFlow {
            global: std::sync::Arc::new(Throttle::new(0)),
            task: std::sync::Arc::new(Throttle::new(0)),
        });
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(7, new_conn_stat("127.0.0.1:17920".into()));
        let mut candidates: HashMap<(IpAddr, u16), PeerCandidate> = HashMap::new();
        candidates.insert(
            ("127.0.0.1".parse().unwrap(), 17903),
            PeerCandidate {
                fails: 0,
                last_try: None,
                sources: PeerSources::TRACKER,
                supports_holepunch: false,
                supports_utp: false,
            },
        );
        let mut next_conn = 0usize;
        fill_peer_slots(
            &spec,
            &peer_id,
            &tx,
            &shared,
            &mut conns,
            &mut candidates,
            &mut next_conn,
            &dl_flow,
        );
        assert_eq!(
            conns.len(),
            2,
            "同 IP 不同端口的 seeder 候选不被已有连接阻断（反 60s 死区）"
        );
        let _ = rx.try_recv();
    }

    #[tokio::test]
    pub(crate) async fn fill_peer_slots_skips_connected_endpoint() {
        let spec = spec_for_fill_test(4);
        let shared = shared_for_fill_test();
        let (tx, mut rx) = mpsc::channel(8);
        let peer_id = [0u8; 20];
        let dl_flow = std::sync::Arc::new(DlFlow {
            global: std::sync::Arc::new(Throttle::new(0)),
            task: std::sync::Arc::new(Throttle::new(0)),
        });
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(7, new_conn_stat("127.0.0.1:17903".into()));
        let mut candidates: HashMap<(IpAddr, u16), PeerCandidate> = HashMap::new();
        candidates.insert(
            ("127.0.0.1".parse().unwrap(), 17903),
            PeerCandidate {
                fails: 0,
                last_try: None,
                sources: PeerSources::TRACKER,
                supports_holepunch: false,
                supports_utp: false,
            },
        );
        let mut next_conn = 0usize;
        fill_peer_slots(
            &spec,
            &peer_id,
            &tx,
            &shared,
            &mut conns,
            &mut candidates,
            &mut next_conn,
            &dl_flow,
        );
        assert_eq!(
            conns.len(),
            1,
            "同端点已有连接时不重复拨出（同一客户端单连接）"
        );
        let _ = rx.try_recv();
    }

    #[test]
    fn gap112_trackpool_announce_url_passthrough_all_variants() {
        assert_eq!(
            announce_url(&TrackerUrl::Http("http://a/ann".into())),
            "http://a/ann"
        );
        assert_eq!(
            announce_url(&TrackerUrl::Ws("ws://b/ann".into())),
            "ws://b/ann"
        );
        assert_eq!(
            announce_url(&TrackerUrl::Udp("udp://c:80/ann".into())),
            "udp://c:80/ann"
        );
    }

    #[test]
    fn gap112_trackpool_live_snapshot_reads_live_counters() {
        let live = Arc::new(std::sync::Mutex::new(LiveStats::default()));
        assert_eq!(live_snapshot(&live), (0, 0, 0));
        {
            let mut st = live.lock().unwrap();
            st.uploaded = 11;
            st.downloaded = 22;
            st.left = 33;
        }
        assert_eq!(live_snapshot(&live), (11, 22, 33));
    }

    #[tokio::test]
    async fn gap112_trackpool_spawn_stopped_announce_reaches_ws_server() {
        let count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let url = gap_ws_announce_server(count.clone()).await;
        let meta = gap_meta(&[0u8; 64], 64);
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 64,
            selected: true,
        }];
        let spec = gap_spec(meta, files, "/tmp/gap112-stopped");
        let shared = Arc::new(EngineShared::for_test());
        spawn_stopped_announce(
            &[TrackerUrl::Ws(url)],
            &spec,
            &GAP112_PEER_ID,
            6881,
            &shared,
            0,
            0,
            0,
        );
        gap_wait_count(&count, 1).await;
    }

    #[tokio::test]
    async fn bt14_spawn_outgoing_peer_dials_via_task_socks5_tunnel() {
        let dial_log = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let fake_addr = listener.local_addr().unwrap();
        let dial_log_task = Arc::clone(&dial_log);
        tokio::spawn(async move {
            loop {
                let Ok((mut conn, _)) = listener.accept().await else {
                    return;
                };
                let log = Arc::clone(&dial_log_task);
                tokio::spawn(async move {
                    let mut head = [0u8; 2];
                    if conn.read_exact(&mut head).await.is_err() {
                        return;
                    }
                    if head[0] != 0x05 {
                        return;
                    }
                    let mut methods = vec![0u8; usize::from(head[1])];
                    if conn.read_exact(&mut methods).await.is_err() {
                        return;
                    }
                    if !methods.contains(&0x00u8) {
                        return;
                    }
                    if conn.write_all(&[0x05, 0x00]).await.is_err() {
                        return;
                    }
                    let mut req = [0u8; 4];
                    if conn.read_exact(&mut req).await.is_err() {
                        return;
                    }
                    if req[1] != 0x01 {
                        return;
                    }
                    let mut addr6 = [0u8; 6];
                    if conn.read_exact(&mut addr6).await.is_err() {
                        return;
                    }
                    log.lock().expect("dial log").push(format!(
                        "{}:{}",
                        std::net::Ipv4Addr::new(addr6[0], addr6[1], addr6[2], addr6[3]),
                        u16::from_be_bytes([addr6[4], addr6[5]])
                    ));
                    let _ = conn
                        .write_all(&[0x05, 0x05, 0x00, 0x01, 0, 0, 0, 0, 0, 0])
                        .await;
                });
            }
        });
        let meta = gap_meta(&[0u8; 64], 64);
        let files = vec![BtFile {
            path: "bt14.bin".into(),
            size: 64,
            selected: true,
        }];
        let mut spec = gap_spec(meta, files, "/tmp/bt14-socks5-dial");
        spec.proxy_endpoint = Some(crate::model::config::ProxyEndpoint {
            url: format!("socks5://{}", fake_addr),
            kind: crate::model::config::ProxyKind::Socks5,
            username: None,
            password: None,
        });
        let peer_port: u16 = 17931;
        let (tx, mut rx) = mpsc::channel(8);
        spawn_outgoing_peer(
            7,
            PeerAddr {
                ip: "127.0.0.1".parse().unwrap(),
                port: peer_port,
            },
            false,
            &spec,
            &GAP112_PEER_ID,
            &crate::engine::shared_for_tests(),
            tx,
            gap_dl_flow(),
        );
        let evt = tokio::time::timeout(std::time::Duration::from_secs(5), rx.recv())
            .await
            .expect("应有 Closed 事件")
            .expect("通道不应关闭");
        assert!(
            matches!(evt, (_, PeerIn::Closed { .. })),
            "socks5 拒绝后应产生 Closed"
        );
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        let log = dial_log.lock().expect("dial log").clone();
        assert_eq!(
            log,
            vec![format!("127.0.0.1:{peer_port}")],
            "peer 拨号目标应经 socks5 CONNECT 抵达代理"
        );
    }

    #[tokio::test]
    async fn gap112_trackpool_spawn_outgoing_peer_live_endpoint_no_immediate_close() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let _accept = tokio::spawn(async move {
            let _ = listener.accept().await;
        });
        let meta = gap_meta(&[0u8; 64], 64);
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 64,
            selected: true,
        }];
        let spec = gap_spec(meta, files, "/tmp/gap112-outgoing");
        let (tx, mut rx) = mpsc::channel(8);
        spawn_outgoing_peer(
            7,
            PeerAddr {
                ip: "127.0.0.1".parse().unwrap(),
                port,
            },
            false,
            &spec,
            &GAP112_PEER_ID,
            &crate::engine::shared_for_tests(),
            tx,
            gap_dl_flow(),
        );
        let first = tokio::time::timeout(Duration::from_millis(2500), rx.recv()).await;
        if let Ok(Some((_, PeerIn::Closed { reason }))) = first {
            assert_ne!(reason, "连接失败", "活端点不得走连接失败臂");
        }
    }

    #[tokio::test]
    async fn gap112_trackpool_spawn_incoming_peer_emits_connected_on_handshake() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let meta = gap_meta(&[0u8; 64], 64);
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 64,
            selected: true,
        }];
        let spec = gap_spec(meta, files, "/tmp/gap112-incoming");
        let (tx, mut rx) = mpsc::channel(8);
        let keep = tokio::spawn(async move {
            let mut cli = tokio::net::TcpStream::connect(addr).await.unwrap();
            let mut hs = Vec::new();
            hs.push(19u8);
            hs.extend_from_slice(b"BitTorrent protocol");
            hs.extend_from_slice(&[0u8; 8]);
            hs.extend_from_slice(&spec.meta.infohash);
            hs.extend_from_slice(&GAP112_REMOTE_ID);
            let _ = cli.write_all(&hs).await;
            tokio::time::sleep(Duration::from_secs(4)).await;
            drop(cli);
        });
        let accepted = tokio::time::timeout(Duration::from_secs(3), listener.accept())
            .await
            .expect("接受入连超时")
            .expect("accept 失败");
        spawn_incoming_peer(
            9,
            accepted.0,
            accepted.1,
            &spec,
            &GAP112_PEER_ID,
            tx,
            gap_dl_flow(),
        );
        let got = tokio::time::timeout(Duration::from_secs(3), rx.recv())
            .await
            .expect("入连握手事件未达")
            .expect("通道关闭");
        let ok =
            matches!(got, (_, PeerIn::Connected { peer_id, .. }) if peer_id == GAP112_REMOTE_ID);
        assert!(ok, "入连握手事件应为 Connected 且对端 peer_id 回填");
        keep.abort();
    }

    #[tokio::test]
    async fn gap112_trackpool_ws_process_response_registers_swarm_and_skips_signals() {
        let ctx = gap_announce_ctx();
        let count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let url = gap_ws_announce_server(count).await;
        let mut sess_ws = WsSession::connect(&url).await.expect("ws 会话可建立");
        let resp = WsAnnounceResponse {
            peer_ids: vec![[1u8; 20], [2u8; 20], ctx.peer_id],
            answers: vec![WsSignal {
                offer_id: "unknown-offer".into(),
                sdp: "v=0".into(),
                peer_id: [1u8; 20],
            }],
            offers_to_answer: vec![WsSignal {
                offer_id: "unknown-offer-2".into(),
                sdp: "v=0".into(),
                peer_id: [2u8; 20],
            }],
            ..Default::default()
        };
        ws_process_response(&ctx, &mut sess_ws, &resp).await;
        let st = ctx.signals.lock().unwrap();
        assert!(
            st.swarm_peers.contains(&[1u8; 20]) && st.swarm_peers.contains(&[2u8; 20]),
            "响应 peer_ids 全量入 swarm 集"
        );
        assert!(
            !st.swarm_peers.contains(&ctx.peer_id),
            "自身从 swarm 集剔除"
        );
        assert!(st.pending_offers.is_empty(), "webrtc 关闭时捎带数组不处理");
    }

    #[tokio::test]
    async fn gap112_trackpool_spawn_outgoing_peer_completes_handshake_connected() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let meta = gap_meta(&[0u8; 64], 64);
        let infohash = meta.infohash;
        let serve = tokio::spawn(async move {
            let Ok((mut sock, _)) = listener.accept().await else {
                return;
            };
            let mut hs = [0u8; 68];
            if sock.read_exact(&mut hs).await.is_err() {
                return;
            }
            let _ = sock
                .write_all(&gap_hs_bytes(&infohash, &GAP112_REMOTE_ID))
                .await;
            tokio::time::sleep(Duration::from_secs(3)).await;
        });
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 64,
            selected: true,
        }];
        let spec = gap_spec(meta, files, "/tmp/gap112-outgoing2");
        let (tx, mut rx) = mpsc::channel(8);
        spawn_outgoing_peer(
            7,
            PeerAddr {
                ip: "127.0.0.1".parse().unwrap(),
                port,
            },
            false,
            &spec,
            &GAP112_PEER_ID,
            &crate::engine::shared_for_tests(),
            tx,
            gap_dl_flow(),
        );
        let got = tokio::time::timeout(Duration::from_secs(3), rx.recv())
            .await
            .expect("出连握手事件未达")
            .expect("通道关闭");
        let ok =
            matches!(got, (_, PeerIn::Connected { peer_id, .. }) if peer_id == GAP112_REMOTE_ID);
        assert!(ok, "出连握手完成应上报 Connected 且对端 peer_id 回填");
        serve.abort();
    }

    #[tokio::test]
    async fn bep52_outgoing_dials_v1_with_upgrade_bit_then_v2_hash_after_note() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let meta = gap_hybrid_meta(&[0u8; 32 * 1024], 16 * 1024);
        let v1 = meta.infohash;
        let v2 = gap_v2_truncated(&meta);
        assert_ne!(v1, v2, "hybrid 双 hash 应不同");
        let seen = Arc::new(std::sync::Mutex::new(Vec::<([u8; 20], [u8; 8])>::new()));
        let seen_clone = seen.clone();
        let serve = tokio::spawn(async move {
            for _ in 0..2 {
                let Ok((mut sock, _)) = listener.accept().await else {
                    return;
                };
                let mut hs = [0u8; 68];
                if sock.read_exact(&mut hs).await.is_err() {
                    return;
                }
                seen_clone.lock().expect("seen 锁").push((
                    <[u8; 20]>::try_from(&hs[28..48]).expect("ih"),
                    <[u8; 8]>::try_from(&hs[20..28]).expect("res"),
                ));
                let reply_ih = {
                    let (ih, _res) = *seen_clone.lock().expect("seen 锁").last().expect("已记录");
                    ih
                };
                let _ = sock
                    .write_all(&gap_hs_bytes(&reply_ih, &GAP112_REMOTE_ID))
                    .await;
            }
        });
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 32 * 1024,
            selected: true,
        }];
        let spec = gap_spec(meta, files, "/tmp/bep52-outgoing");
        let shared = crate::engine::shared_for_tests();
        let (tx, mut rx) = mpsc::channel(8);
        spawn_outgoing_peer(
            7,
            PeerAddr {
                ip: "127.0.0.1".parse().unwrap(),
                port,
            },
            false,
            &spec,
            &GAP112_PEER_ID,
            &shared,
            tx.clone(),
            gap_dl_flow(),
        );
        let got = tokio::time::timeout(Duration::from_secs(3), rx.recv())
            .await
            .expect("第一次出连握手事件未达")
            .expect("通道关闭");
        assert!(
            matches!(got, (_, PeerIn::Connected { .. })),
            "v1 hash + 升级位首连应成功"
        );
        let (ih1, res1) = *seen.lock().expect("seen 锁").first().expect("已记录");
        assert_eq!(ih1, v1, "未标记 v2 的对端首连用 v1 hash 拨号");
        assert_eq!(
            res1[7] & 0x10,
            0x10,
            "hybrid 任务以 v1 拨号须声明 v2 升级位"
        );
        serve.abort();

        let listener2 = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port2 = listener2.local_addr().unwrap().port();
        shared.note_peer_v2("127.0.0.1".parse().unwrap(), port2);
        let seen2 = Arc::new(std::sync::Mutex::new(Vec::<([u8; 20], [u8; 8])>::new()));
        let seen2_clone = seen2.clone();
        let serve2 = tokio::spawn(async move {
            let Ok((mut sock, _)) = listener2.accept().await else {
                return;
            };
            let mut hs = [0u8; 68];
            if sock.read_exact(&mut hs).await.is_err() {
                return;
            }
            seen2_clone.lock().expect("seen 锁").push((
                <[u8; 20]>::try_from(&hs[28..48]).expect("ih"),
                <[u8; 8]>::try_from(&hs[20..28]).expect("res"),
            ));
            let _ = sock.write_all(&gap_hs_bytes(&v2, &GAP112_REMOTE_ID)).await;
            tokio::time::sleep(Duration::from_secs(2)).await;
        });
        let (tx2, mut rx2) = mpsc::channel(8);
        spawn_outgoing_peer(
            8,
            PeerAddr {
                ip: "127.0.0.1".parse().unwrap(),
                port: port2,
            },
            false,
            &spec,
            &GAP112_PEER_ID,
            &shared,
            tx2,
            gap_dl_flow(),
        );
        let got2 = tokio::time::timeout(Duration::from_secs(3), rx2.recv())
            .await
            .expect("第二次出连握手事件未达")
            .expect("通道关闭");
        assert!(
            matches!(got2, (_, PeerIn::Connected { .. })),
            "标记 v2 后 v2 截断 hash 拨号应握手成功"
        );
        let (ih2, res2) = *seen2.lock().expect("seen 锁").first().expect("已记录");
        assert_eq!(ih2, v2, "已声明 v2 的对端出连升级用 v2 截断 hash");
        assert_eq!(res2[7] & 0x10, 0, "v2 hash 拨号不再重复声明升级位");
        serve2.abort();
    }

    #[tokio::test]
    async fn bep52_inbound_v2_hash_handshake_attaches_hybrid() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let meta = gap_hybrid_meta(&[0u8; 32 * 1024], 16 * 1024);
        let v2 = gap_v2_truncated(&meta);
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 32 * 1024,
            selected: true,
        }];
        let spec = gap_spec(meta, files, "/tmp/bep52-inbound");
        let (tx, mut rx) = mpsc::channel(8);
        let keep = tokio::spawn(async move {
            let mut cli = tokio::net::TcpStream::connect(addr).await.unwrap();
            let mut out = Vec::new();
            out.push(19u8);
            out.extend_from_slice(b"BitTorrent protocol");
            out.extend_from_slice(&[0, 0, 0, 0, 0x10, 0, 0, 0x10u8]);
            out.extend_from_slice(&v2);
            out.extend_from_slice(&GAP112_REMOTE_ID);
            let _ = cli.write_all(&out).await;
            tokio::time::sleep(Duration::from_secs(4)).await;
            drop(cli);
        });
        let accepted = tokio::time::timeout(Duration::from_secs(3), listener.accept())
            .await
            .expect("接受入连超时")
            .expect("accept 失败");
        spawn_incoming_peer(
            9,
            accepted.0,
            accepted.1,
            &spec,
            &GAP112_PEER_ID,
            tx,
            gap_dl_flow(),
        );
        let got = tokio::time::timeout(Duration::from_secs(3), rx.recv())
            .await
            .expect("入站握手事件未达")
            .expect("通道关闭");
        let ok = matches!(
            got,
            (_, PeerIn::Connected { v2: true, peer_id, .. }) if peer_id == GAP112_REMOTE_ID
        );
        assert!(ok, "v2 截断 hash 入站握手应归属混合任务且标记 v2");
        keep.abort();
    }

    #[tokio::test]
    async fn bep52_v1_only_task_rejects_v2_claiming_inbound() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let meta = gap_meta(&[0u8; 64], 64);
        assert!(meta.infohash_v2.is_none(), "gap_meta 应为 v1-only");
        let v1 = meta.infohash;
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 64,
            selected: true,
        }];
        let spec = gap_spec(meta, files, "/tmp/bep52-v1reject");
        let (tx, mut rx) = mpsc::channel(8);
        let keep = tokio::spawn(async move {
            let mut cli = tokio::net::TcpStream::connect(addr).await.unwrap();
            let mut out = Vec::new();
            out.push(19u8);
            out.extend_from_slice(b"BitTorrent protocol");
            out.extend_from_slice(&[0, 0, 0, 0, 0x10, 0, 0, 0x10u8]);
            out.extend_from_slice(&v1);
            out.extend_from_slice(&GAP112_REMOTE_ID);
            let _ = cli.write_all(&out).await;
            let mut echo = [0u8; 68];
            let _ = cli.read_exact(&mut echo).await;
            tokio::time::sleep(Duration::from_secs(4)).await;
            drop(cli);
        });
        let accepted = tokio::time::timeout(Duration::from_secs(3), listener.accept())
            .await
            .expect("接受入连超时")
            .expect("accept 失败");
        spawn_incoming_peer(
            10,
            accepted.0,
            accepted.1,
            &spec,
            &GAP112_PEER_ID,
            tx,
            gap_dl_flow(),
        );
        let got = tokio::time::timeout(Duration::from_secs(3), rx.recv())
            .await
            .expect("入站握手事件未达")
            .expect("通道关闭");
        assert!(
            matches!(got, (_, PeerIn::Closed { reason }) if reason.contains("invalid infohash")),
            "v1-only 任务 + 对端声明 v2 应按 libtorrent invalid_info_hash 断开"
        );
        keep.abort();
    }
}
