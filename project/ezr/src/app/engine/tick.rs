use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::app::App;
use crate::engine::Cmd;
use crate::model::speed::SpeedWindow;
use crate::model::{slots, FailKind, Protocol, TaskState};

const SPEED_TICK: Duration = Duration::from_secs(1);

impl App {
    pub async fn tick(&mut self) {
        let now = Instant::now();
        let dt = now
            .duration_since(self.last_tick)
            .as_secs_f64()
            .clamp(0.001, 0.5);
        self.last_tick = now;
        self.frame = self.frame.wrapping_add(1);

        self.tick_consume_events().await;
        self.tick_consume_meta_events().await;
        self.tick_grant_and_start().await;
        self.tick_seed_resume().await;
        self.prune_done_group_seed_verify();
        self.tick_retry_countdown(dt).await;
        self.tick_seed_countdown(dt);
        self.tick_speed_and_session(now);
        self.tick_housekeeping(now);
        self.tick_clamp_selection(now);
    }

    async fn tick_consume_meta_events(&mut self) {
        loop {
            match self.meta_evt_rx.try_recv() {
                Ok(crate::bt::metasession::MetaEvent::Progress {
                    conns,
                    pieces,
                    total,
                }) => {
                    self.meta_conns = conns;
                    self.meta_pieces = pieces;
                    if total > 0 {
                        self.meta_total = total;
                    }
                }
                Ok(crate::bt::metasession::MetaEvent::Ready(meta)) => {
                    let magnet = self.meta_magnet.clone();
                    let seed = self
                        .meta_session
                        .as_ref()
                        .map(|h| h.discovered())
                        .unwrap_or_default();
                    let btih_hex = crate::bt::tracker::hex_lower(&meta.infohash);
                    self.close_magnet_meta();
                    self.meta_seed_peers = seed;
                    self.open_magnet_confirm_dialog(&magnet, &meta);
                    let _ = btih_hex;
                }
                Err(tokio::sync::mpsc::error::TryRecvError::Empty) => break,
                Err(tokio::sync::mpsc::error::TryRecvError::Disconnected) => break,
            }
        }
    }

    async fn tick_consume_events(&mut self) {
        loop {
            match self.evt_rx.try_recv() {
                Ok(evt) => self.on_evt(evt).await,
                Err(tokio::sync::mpsc::error::TryRecvError::Empty) => break,
                Err(tokio::sync::mpsc::error::TryRecvError::Disconnected) => break,
            }
        }
    }

    async fn tick_grant_and_start(&mut self) {
        let granted = {
            let tasks = &mut self.tasks;
            slots::allocate(tasks, self.max_slots)
        };
        for id in granted {
            let Some(idx) = self.tasks.iter().position(|t| t.id == id) else {
                continue;
            };
            if self.tasks[idx].protocol == Protocol::Bt && self.bt_stopping.contains_key(&id) {
                // 旧 BT 引擎尚未确认退出（BtStopped 未到）：先归还槽位，
                // 等 BtStopped 清除登记后下一轮重新授予并启动。
                self.tasks[idx].has_slot = false;
                continue;
            }
            if !self.disk_precheck(idx) {
                continue;
            }
            self.tasks[idx].probed = false;
            if self.tasks[idx].protocol == Protocol::Bt {
                self.start_bt_from_slot(idx, false).await;
                continue;
            }
            self.launch_http_slot(idx).await;
        }
    }

    async fn launch_http_slot(&mut self, idx: usize) {
        let choice = self.tasks[idx].proxy.clone();
        let endpoint = self.resolve_endpoint(&choice);
        self.bake_block_size(idx);
        let spec = self.make_spec(&self.tasks[idx], endpoint);
        self.engine.send(Cmd::Start { spec }).await;
    }

    async fn start_bt_from_slot(&mut self, idx: usize, seeding: bool) {
        let source = self.tasks[idx]
            .bt
            .as_ref()
            .map(|b| b.source.clone())
            .unwrap_or_else(|| self.tasks[idx].url.clone());
        // 元数据解析（十轮 BugE）：优先落库 info_bytes_b64（qBt 自足策略，
        // 任务创建时已固化 info 字典），失败回退原 .torrent 文件；磁力任务
        // 无文件可回退，落库即唯一来源。
        let meta = self.tasks[idx]
            .bt
            .as_ref()
            .and_then(|b| b.info_bytes_b64.as_deref())
            .and_then(|b64| {
                use base64::Engine as _;
                base64::engine::general_purpose::STANDARD.decode(b64).ok()
            })
            .and_then(|b| crate::bt::metainfo::TorrentMeta::from_info_bytes(&b).ok())
            .or_else(|| {
                if source.to_ascii_lowercase().starts_with("magnet:?") {
                    None
                } else {
                    std::fs::read(crate::model::config::expand_tilde(&source))
                        .ok()
                        .and_then(|b| crate::bt::metainfo::TorrentMeta::parse(&b).ok())
                }
            });
        let Some(mut meta) = meta else {
            let t = &mut self.tasks[idx];
            t.state = TaskState::Failed;
            t.fail_kind = Some(FailKind::Fatal);
            t.retry_in = None;
            t.has_slot = false;
            t.error = Some(format!("无法读取种子元数据：{source}"));
            let name = t.name.clone();
            self.set_toast(format!(
                "✘ 无法读取种子元数据：{name}，不自动重试，按 R 手动重试"
            ));
            return;
        };
        // 十轮 BugD：下载态重启且无 sidecar 但任务声称有进度 → 全量逐块
        // SHA-1 重校验 + 重建 sidecar（qBt recheck 同源），不从零重下。
        let sidecar_path = {
            let t = &self.tasks[idx];
            crate::model::namegen::sidecar_path_of(&t.save_dir, &t.name)
        };
        // BEP-52 重启免重取层（libtorrent fastresume 保存 merkle 树同源）：
        // sidecar 内有 v2 piece 层则先恢复并重建 v2 校验器，recheck 不再因
        // 层缺失空转失败（上轮登记的 v2-only 重启 recheck 窗口销项）。
        if meta.meta_version != crate::bt::metainfo::MetaVersion::V1 {
            if let Some(sc) = crate::model::BtSidecar::load_full(&sidecar_path) {
                let layers = sc.decoded_piece_layers();
                meta.restore_piece_layers(&layers);
            }
        }
        let recheck_all = !seeding
            && self.tasks[idx].downloaded > 0
            && !std::path::Path::new(&sidecar_path).exists();
        self.tasks[idx].state = if seeding {
            // 十轮 BugC：做种重启先逐块校验数据完整性，状态显示「校验中」，
            // Evt::BtVerified 到达后翻转为做种/下载（校验不全降级补差）。
            TaskState::Verifying
        } else {
            TaskState::Downloading
        };
        let task_id = self.tasks[idx].id;
        let seed_peers = self.tasks[idx]
            .bt
            .as_ref()
            .map(|b| b.seed_peers.clone())
            .unwrap_or_default();
        let spec = Box::new(self.make_bt_spec(&self.tasks[idx], &meta, seeding, recheck_all));
        self.engine.send(Cmd::StartBt { spec }).await;
        if !seed_peers.is_empty() {
            let peers: Vec<crate::bt::tracker::PeerAddr> = seed_peers
                .iter()
                .filter_map(|s| {
                    let (host, port_raw) = s.rsplit_once(':')?;
                    let port = port_raw.parse::<u16>().ok()?;
                    let ip = host
                        .trim_start_matches('[')
                        .trim_end_matches(']')
                        .parse::<std::net::IpAddr>()
                        .ok()?;
                    Some(crate::bt::tracker::PeerAddr { ip, port })
                })
                .collect();
            if !peers.is_empty() {
                self.engine
                    .send(Cmd::BtSeedPeers { id: task_id, peers })
                    .await;
            }
        }
    }

    pub(crate) fn prune_done_group_seed_verify(&mut self) {
        self.seed_verify_done_group.retain(|id| {
            self.tasks
                .iter()
                .any(|t| t.id == *id && t.state == TaskState::Verifying)
        });
    }

    /// 十轮 BugA/BugH：做种态任务重启恢复（含已完成 BT 任务空格重启）。
    /// 恢复出的「校验中」任务逐个直启做种引擎（spec.seeding=true），校验完成
    /// 由 Evt::BtVerified 翻转回做种/下载态；校验期间串行（一次一个），避免
    /// 多个大种子并发逐块 SHA-1 把下载槽位长时间占满（qBt recheck 串行同源）。
    async fn tick_seed_resume(&mut self) {
        if self.seed_resume_active {
            return;
        }
        self.pending_seed_resume
            .retain(|id| self.tasks.iter().any(|t| t.id == *id));
        let Some(&id) = self.pending_seed_resume.first() else {
            return;
        };
        let Some(idx) = self.tasks.iter().position(|t| t.id == id) else {
            return;
        };
        if !self.tasks[idx].protocol.is_bt() || self.tasks[idx].state != TaskState::Verifying {
            self.pending_seed_resume.remove(0);
            return;
        }
        if self.bt_stopping.contains_key(&id) {
            return;
        }
        self.seed_resume_active = true;
        self.start_bt_from_slot(idx, true).await;
        self.pending_seed_resume.retain(|x| *x != id);
        if self
            .tasks
            .iter()
            .find(|t| t.id == id)
            .is_none_or(|t| t.state != TaskState::Verifying)
        {
            // 启动失败（元数据不可解转 Failed）或状态已漂移：放行下一个待校验任务
            self.seed_resume_active = false;
        }
    }

    async fn tick_retry_countdown(&mut self, dt: f64) {
        let mut expired: Vec<u32> = Vec::new();
        for t in &mut self.tasks {
            if t.state == TaskState::Failed {
                if let Some(left) = t.retry_in.as_mut() {
                    *left -= dt;
                    if *left <= 0.0 {
                        t.retry_in = None;
                        t.state = TaskState::Queued;
                        t.error = None;
                        expired.push(t.id);
                    }
                }
            }
        }
        for id in &expired {
            self.send_retry_start(*id).await;
        }
        let retry_starts: Vec<u32> = self
            .tasks
            .iter()
            .filter(|t| {
                t.state == TaskState::Queued && t.has_slot && t.probed && !expired.contains(&t.id)
            })
            .map(|t| t.id)
            .collect();
        for id in retry_starts {
            self.send_retry_start(id).await;
        }
    }

    /// 做种退出评估与自动停止（09-bt-engine-13/23，QA-BE-13/23）。
    /// 未配置 [bt.seed_exit_rule] 时走 default_seed_duration_m 倒计时（逐帧 dt
    /// 累计、归零即停）；任一键配置时倒计时失效，改按 AND 评估已配置条件
    /// （share_ratio_gt 实时分享率、seeders_count_gt 实时 x1 连接种子、
    /// seed_duration_m 做种累计时长），随 tick 秒级评估、满足即时收尾。
    /// 做种累计时长仅 Seeding 态累加，跨暂停/重启经注册表续走（FR-02-22）。
    /// 归零/满足落点与空格提前停止共用 finish_seeding（仅 toast 文案不同）。
    fn tick_seed_countdown(&mut self, dt: f64) {
        let rule = self.cfg.seed_exit_rule;
        let rule_active = rule.is_some_and(|r| r.any_configured());
        let mut expired: Vec<u32> = Vec::new();
        for t in &mut self.tasks {
            if t.state != TaskState::Seeding {
                continue;
            }
            t.seed_elapsed += dt;
            if rule_active {
                let r = rule.unwrap_or(crate::model::config::SeedExitRule {
                    share_ratio_gt: None,
                    seeders_count_gt: None,
                    seed_duration_m: None,
                });
                let ratio_ok = r.share_ratio_gt.is_none_or(|a| t.share_ratio_value() >= a);
                let seeds_ok = r.seeders_count_gt.is_none_or(|b| (t.seeders as u64) >= b);
                let dur_ok = r
                    .seed_duration_m
                    .is_none_or(|c| t.seed_elapsed >= (c * 60) as f64);
                if ratio_ok && seeds_ok && dur_ok {
                    expired.push(t.id);
                }
            } else {
                t.seed_left -= dt;
                if t.seed_left <= 0.0 {
                    t.seed_left = 0.0;
                    expired.push(t.id);
                }
            }
        }
        for id in expired {
            let Some(idx) = self.tasks.iter().position(|t| t.id == id) else {
                continue;
            };
            let name = self.tasks[idx].name.clone();
            self.finish_seeding(idx, format!("✓ 做种结束: {name}"));
        }
    }

    pub(super) fn tick_speed_and_session(&mut self, now: Instant) {
        for t in self.tasks.iter_mut() {
            if t.state != TaskState::Downloading {
                t.speed = 0.0;
            }
        }
        let speed_due = now.duration_since(self.last_speed_tick) >= SPEED_TICK;
        if speed_due {
            self.last_speed_tick = now;
            // HTTP 与 BT 同口径（FR-01-102 v1.39/D63③）：任务速度一律由
            // per-conn EMA 汇总（Σ 与并发 panel 行同源），独立任务级 EMA 链废除。
            self.sample_conn_speed_display();
            self.sample_bt_conn_speed_display();
        }
        let global_dl = self.global_dl_speed();
        let gained = self.fold_session_gained();
        self.session_bytes += gained;
        if speed_due {
            self.push_hist(global_dl, 0.0);
        }
    }

    fn fold_session_gained(&mut self) -> u64 {
        let mut gained: u64 = 0;
        for t in self.tasks.iter() {
            match self.session_seen.get(&t.id).copied() {
                None => {
                    self.session_seen.insert(t.id, t.downloaded);
                }
                Some(prev) if t.downloaded > prev => {
                    gained += t.downloaded - prev;
                    self.session_seen.insert(t.id, t.downloaded);
                }
                Some(_) => {}
            }
        }
        gained
    }

    fn zero_idle_conn_speeds(&mut self) {
        for t in &self.tasks {
            if t.state != TaskState::Downloading {
                for ((tid, _), d) in self.conn_speed.iter_mut() {
                    if *tid == t.id {
                        d.zero();
                    }
                }
            }
        }
    }

    fn apply_conn_speed_totals(&mut self, totals: &HashMap<u32, f64>) {
        for t in self.tasks.iter_mut() {
            if t.state == TaskState::Downloading {
                t.speed = totals.get(&t.id).copied().unwrap_or(0.0);
            }
        }
    }

    pub(super) fn sample_conn_speed_display(&mut self) {
        self.zero_idle_conn_speeds();
        let mut totals: HashMap<u32, f64> = HashMap::new();
        for t in &self.tasks {
            if t.state != TaskState::Downloading {
                continue;
            }
            let mut sum = 0.0f64;
            for c in &t.connections {
                let key = (t.id, c.id);
                let active = crate::model::conn_transferring(c.cap(), c.done);
                let d = self.conn_speed.entry(key).or_default();
                if !active {
                    d.zero();
                    continue;
                }
                let sample = self
                    .conn_windows
                    .get_mut(&key)
                    .map(SpeedWindow::rate)
                    .unwrap_or(0.0);
                d.push(sample);
                sum += d.value();
            }
            totals.insert(t.id, sum);
        }
        self.apply_conn_speed_totals(&totals);
    }

    pub(super) fn sample_bt_conn_speed_display(&mut self) {
        let task_ids: Vec<u32> = self.bt_conns.keys().copied().collect();
        let mut totals: HashMap<u32, (f64, f64)> = HashMap::new();
        for tid in task_ids {
            let active = self
                .tasks
                .iter()
                .find(|t| t.id == tid)
                .is_some_and(|t| t.state.shows_conns());
            let Some(rows) = self.bt_conns.get(&tid) else {
                continue;
            };
            let conn_ids: Vec<usize> = rows.iter().map(|r| r.id).collect();
            let sum = self.bt_conn_speed_sum(tid, &conn_ids, active);
            if active {
                totals.insert(tid, sum);
            }
        }
        self.apply_bt_speed_totals(&totals);
    }

    fn bt_conn_speed_sum(&mut self, tid: u32, conn_ids: &[usize], active: bool) -> (f64, f64) {
        let mut sum = (0.0f64, 0.0f64);
        for &cid in conn_ids {
            let key = (tid, cid);
            if !active {
                if let Some(st) = self.bt_conn_stats.get_mut(&key) {
                    st.down_ema.zero();
                    st.up_ema.zero();
                }
                continue;
            }
            if let Some(st) = self.bt_conn_stats.get_mut(&key) {
                let (down, up) = (st.down_win.rate(), st.up_win.rate());
                st.down_ema.push(down);
                st.up_ema.push(up);
                sum.0 += st.down_ema.value();
                sum.1 += st.up_ema.value();
            }
        }
        sum
    }

    fn apply_bt_speed_totals(&mut self, totals: &HashMap<u32, (f64, f64)>) {
        for t in self.tasks.iter_mut() {
            if t.protocol.is_bt() && t.state.shows_conns() {
                apply_speed_pair(t, totals.get(&t.id));
            }
        }
    }

    fn tick_housekeeping(&mut self, now: Instant) {
        if let Some(u) = self.toast_until {
            if now > u {
                self.toast = None;
                self.toast_until = None;
            }
        }
        // bt_stopping 兜底：正常路径 BtStopped/BtFailed 必然清除登记；
        // 引擎任务若异常挂死（不退也不报），登记滞留会让任务永远无法
        // 再启动，故超时强制放行（正常停止在秒级完成，180s 极宽裕）。
        const BT_STOPPING_FAILOPEN_SECS: u64 = 180;
        self.bt_stopping
            .retain(|_, at| now.duration_since(*at).as_secs() < BT_STOPPING_FAILOPEN_SECS);
        if self.last_save.elapsed().as_secs() >= 5 {
            self.save_registry();
        }
    }

    fn clamp_list_selection(&mut self, flen: usize) {
        if flen == 0 {
            self.selected = 0;
            self.scroll = 0;
            return;
        }
        if self.selected >= flen {
            self.selected = flen - 1;
        }
        let selection_changed = self.last_selected != self.selected;
        let vis = self.visible_rows.max(1);
        if selection_changed {
            if self.scroll > self.selected {
                self.scroll = self.selected;
            }
            if self.selected >= self.scroll + vis {
                self.scroll = self.selected + 1 - vis;
            }
        }
        let max_scroll = flen.saturating_sub(vis);
        self.scroll = self.scroll.min(max_scroll);
    }

    fn tick_clamp_selection(&mut self, now: Instant) {
        let flen = self.filtered().len();
        self.clamp_list_selection(flen);
        self.last_selected = self.selected;
        if self.conns_scroll_for != self.selected {
            self.conns_scroll_for = self.selected;
            self.conns_scroll = 0;
            self.conns_sel = 0;
            self.conns_hscroll = 0;
        }
        let clen = self
            .sel_task()
            .filter(|t| t.state.shows_conns())
            .map_or(0, |t| {
                if t.protocol.is_bt() {
                    self.bt_conns.get(&t.id).map_or(0, Vec::len)
                } else {
                    t.connections.len()
                }
            });
        if self.conns_sel >= clen.max(1) {
            self.conns_sel = clen.saturating_sub(1);
        }
        let cvis = self.visible_conns_rows.max(1);
        self.conns_scroll = self.conns_scroll.min(clen.saturating_sub(cvis));
        self.conns_hscroll = self.conns_hscroll.min(self.conns_max_hscroll);
        self.sb_hold_tick(now);
    }

    async fn send_retry_start(&mut self, id: u32) {
        let Some(idx) = self.tasks.iter().position(|t| t.id == id) else {
            return;
        };
        if self.tasks[idx].protocol == Protocol::Bt {
            if let Some(t) = self.tasks.iter_mut().find(|t| t.id == id) {
                t.made_progress = false;
                t.probed = false;
            }
            self.start_bt_from_slot(idx, false).await;
            return;
        }
        self.launch_http_slot(idx).await;
        if let Some(t) = self.tasks.iter_mut().find(|t| t.id == id) {
            t.made_progress = false;
            t.probed = false;
        }
    }
}

#[cfg(test)]
mod bt_route_tests {
    use tokio::sync::mpsc;

    use super::*;
    use crate::app::testutil::{assert_no_cmd, recv_cmd};
    use crate::engine::EngineHandle;
    use crate::model::BtTaskData;

    fn make_app(tag: &str) -> App {
        crate::app::testutil::make_app_in("ezr-btroute", tag)
    }

    fn write_torrent(dir: &std::path::Path, file_name: &str) -> String {
        crate::tests::support::write_announce_list_torrent(dir, file_name, None)
    }

    fn bt_task(id: u32, source: &str) -> crate::model::Task {
        let mut t = crate::model::Task::new_queued(
            id,
            "tor".to_string(),
            crate::model::Protocol::Bt,
            source.to_string(),
            "/dl".to_string(),
            20,
            3,
            None,
            crate::model::ProxyChoice::Direct,
            crate::model::unix_now(),
        );
        t.probed = true;
        t.total = 12;
        t.bt = Some(BtTaskData {
            source: source.to_string(),
            trackers: vec!["udp://seed/ann".to_string()],
            piece_length: 4,
            files: vec![crate::model::BtFile {
                path: "tor".to_string(),
                size: 12,
                selected: true,
            }],
            upload_paused: false,
            sequential: false,
            magnet: None,
            btih_hex: None,
            info_bytes_b64: None,
            seed_peers: Vec::new(),
            private: false,
        });
        t
    }

    #[tokio::test]
    async fn bt_task_granted_slot_starts_bt_engine_not_http() {
        let mut app = make_app("grant-bt");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btroute-grant");
        let path = write_torrent(&dir, "a.torrent");
        app.tasks.push(bt_task(1, &path));
        app.tick_grant_and_start().await;
        match recv_cmd(&mut spy_rx).await {
            Cmd::StartBt { spec } => {
                assert_eq!(spec.id, 1);
                assert_eq!(spec.source, path, "BT 启动必须携带种子来源");
            }
            other => panic!("BT 任务获槽应发 StartBt，实际: {other:?}"),
        }
        assert_eq!(
            app.tasks[0].state,
            TaskState::Downloading,
            "BT 无探测流程：获槽启动即转下载中"
        );
        assert!(app.tasks[0].has_slot);
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn magnet_task_with_seed_peers_sends_bt_seed_peers_after_start() {
        let mut app = make_app("grant-magnet-seed");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        let mut info = std::collections::BTreeMap::new();
        info.insert(b"length".to_vec(), crate::bt::bencode::BValue::Int(96));
        info.insert(
            b"name".to_vec(),
            crate::bt::bencode::BValue::Bytes(b"mag-seed.bin".to_vec()),
        );
        info.insert(
            b"piece length".to_vec(),
            crate::bt::bencode::BValue::Int(16384),
        );
        info.insert(
            b"pieces".to_vec(),
            crate::bt::bencode::BValue::Bytes(vec![0u8; 20]),
        );
        let info_bytes = crate::bt::bencode::encode(&crate::bt::bencode::BValue::Dict(info));
        use base64::Engine as _;
        let source = "magnet:?xt=urn:btih:0000000000000000000000000000000000000000".to_string();
        let mut t = bt_task(7, &source);
        if let Some(b) = t.bt.as_mut() {
            b.info_bytes_b64 = Some(base64::engine::general_purpose::STANDARD.encode(&info_bytes));
            b.seed_peers = vec![
                "127.0.0.1:51413".to_string(),
                "not-a-peer".to_string(),
                "[::1]:6881".to_string(),
            ];
        }
        app.tasks.push(t);
        app.tick_grant_and_start().await;
        match recv_cmd(&mut spy_rx).await {
            Cmd::StartBt { spec } => assert_eq!(spec.id, 7),
            other => panic!("磁力任务获槽应发 StartBt，实际: {other:?}"),
        }
        match recv_cmd(&mut spy_rx).await {
            Cmd::BtSeedPeers { id, peers } => {
                assert_eq!(id, 7);
                assert_eq!(peers.len(), 2, "非法条目过滤后应恰余 2 个端点");
                assert!(peers.contains(&crate::bt::tracker::PeerAddr {
                    ip: std::net::IpAddr::from([127, 0, 0, 1]),
                    port: 51413,
                }));
                assert!(peers.contains(&crate::bt::tracker::PeerAddr {
                    ip: std::net::IpAddr::from([0u16, 0, 0, 0, 0, 0, 0, 1]),
                    port: 6881,
                }));
            }
            other => panic!("携带 seed_peers 的磁力任务应随后发 BtSeedPeers，实际: {other:?}"),
        }
        app.shutdown().await;
    }

    #[tokio::test]
    async fn bt_task_in_bt_stopping_waits_for_old_engine_exit() {
        // 旧引擎尚未确认退出（bt_stopping 在册）时不得拉起新引擎：
        // 双引擎同写文件与 sidecar 是「暂停→继续进度清零」的根因。
        let mut app = make_app("gate-bt-stopping");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btroute-gate");
        let path = write_torrent(&dir, "a.torrent");
        app.tasks.push(bt_task(1, &path));
        app.bt_stopping.insert(1, std::time::Instant::now());
        app.tick_grant_and_start().await;
        assert_no_cmd(&mut spy_rx).await;
        assert_eq!(
            app.tasks[0].state,
            TaskState::Queued,
            "登记未清除前任务保持排队等待"
        );
        assert!(
            !app.tasks[0].has_slot,
            "跳过启动时归还槽位，登记清除后下一轮重新授予"
        );
        // 登记 BtStopped 清除后，下一轮调度正常启动。
        app.bt_stopping.remove(&1);
        app.tick_grant_and_start().await;
        match recv_cmd(&mut spy_rx).await {
            Cmd::StartBt { spec } => assert_eq!(spec.id, 1),
            other => panic!("登记清除后应正常启动，实际: {other:?}"),
        }
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bt_stopping_failsafe_expires_stale_registration() {
        // 兜底：登记滞留（引擎挂死既不退也不报）超时后放行，
        // 任务不能被永久卡死。
        let mut app = make_app("gate-bt-failsafe");
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btroute-failsafe");
        app.tasks.push(bt_task(1, "unused.torrent"));
        let stale = std::time::Instant::now() - std::time::Duration::from_secs(600);
        app.bt_stopping.insert(1, stale);
        app.tick_housekeeping(std::time::Instant::now());
        assert!(
            !app.bt_stopping.contains_key(&1),
            "超时兜底必须清除过期登记"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn http_task_granted_slot_keeps_http_start() {
        let mut app = make_app("grant-http");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        app.tasks.push(crate::model::sample_task());
        app.tick_grant_and_start().await;
        match recv_cmd(&mut spy_rx).await {
            Cmd::Start { spec } => {
                assert_eq!(spec.id, 1);
                assert_eq!(spec.url, "http://x/f.bin", "HTTP 任务获槽仍走 HTTP 引擎");
            }
            other => panic!("HTTP 任务获槽应发 Start，实际: {other:?}"),
        }
        assert_eq!(app.tasks[0].state, TaskState::Queued, "HTTP 等探测事件转态");
        app.shutdown().await;
    }

    #[tokio::test]
    async fn bt_task_with_missing_torrent_fails_fatal_without_engine_cmd() {
        let mut app = make_app("grant-bt-missing");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        app.tasks.push(bt_task(1, "/nonexistent/dir/a.torrent"));
        app.tick_grant_and_start().await;
        assert_no_cmd(&mut spy_rx).await;
        let t = &app.tasks[0];
        assert_eq!(t.state, TaskState::Failed, "种子不可读 = 启动失败");
        assert_eq!(t.fail_kind, Some(FailKind::Fatal));
        assert!(!t.has_slot, "失败释放槽位");
        assert!(
            t.error
                .as_deref()
                .is_some_and(|m| m.contains("无法读取种子元数据")),
            "错误文案: {:?}",
            t.error
        );
        app.shutdown().await;
    }

    #[tokio::test]
    async fn bt_retry_start_routes_to_bt_engine() {
        let mut app = make_app("retry-bt");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btroute-retry");
        let path = write_torrent(&dir, "r.torrent");
        let mut t = bt_task(7, &path);
        t.state = TaskState::Queued;
        t.has_slot = true;
        app.tasks.push(t);
        app.send_retry_start(7).await;
        match recv_cmd(&mut spy_rx).await {
            Cmd::StartBt { spec } => assert_eq!(spec.id, 7, "BT 自动重试必须走 BT 引擎"),
            other => panic!("BT 重试应发 StartBt，实际: {other:?}"),
        }
        assert_eq!(app.tasks[0].state, TaskState::Downloading);
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_add_bt_defers_engine_start_to_slot_grant() {
        let mut app = make_app("add-bt-defer");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btroute-add");
        let path = write_torrent(&dir, "a.torrent");
        let bytes = std::fs::read(&path).unwrap();
        let meta = crate::bt::metainfo::TorrentMeta::parse(&bytes).unwrap();
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        assert_eq!(app.tasks.len(), 1);
        assert_eq!(
            app.tasks[0].state,
            TaskState::Queued,
            "确认后任务入等待队列（与 HTTP 同一排队口径）"
        );
        assert_no_cmd(&mut spy_rx).await;
        app.tick_grant_and_start().await;
        match recv_cmd(&mut spy_rx).await {
            Cmd::StartBt { spec } => assert_eq!(spec.id, app.tasks[0].id),
            other => panic!("获槽后应发 StartBt，实际: {other:?}"),
        }
        assert_eq!(app.tasks[0].state, TaskState::Downloading);
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn seed_resume_starts_bt_engine_in_seeding_mode() {
        // 十轮 BugA：恢复出的「校验中」任务由 tick_seed_resume 直启做种引擎
        // （spec.seeding=true），不再永远停在「做种中」却不连任何源。
        let mut app = make_app("seed-resume-mode");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-seedresume-mode");
        let path = write_torrent(&dir, "s.torrent");
        let mut t = bt_task(9, &path);
        t.state = TaskState::Verifying;
        app.tasks.push(t);
        app.pending_seed_resume.push(9);
        app.tick_seed_resume().await;
        match recv_cmd(&mut spy_rx).await {
            Cmd::StartBt { spec } => {
                assert_eq!(spec.id, 9);
                assert!(spec.seeding, "做种重启必须以做种模式启动引擎");
                assert!(!spec.recheck_all, "做种模式预填全集，无需 recheck 标记");
            }
            other => panic!("做种重启应发 StartBt，实际: {other:?}"),
        }
        assert_eq!(app.tasks[0].state, TaskState::Verifying);
        assert!(app.pending_seed_resume.is_empty());
        assert!(app.seed_resume_active, "串行闸在 BtVerified 前保持关闭");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn seed_resume_with_unreadable_meta_fails_and_releases_gate() {
        // 启动失败（元数据不可解）不得卡死串行闸，后续待校验任务照常轮转。
        let mut app = make_app("seed-resume-fail");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        let mut t = bt_task(12, "/nonexistent/x.torrent");
        t.state = TaskState::Verifying;
        app.tasks.push(t);
        app.pending_seed_resume.push(12);
        app.tick_seed_resume().await;
        assert_no_cmd(&mut spy_rx).await;
        assert_eq!(app.tasks[0].state, TaskState::Failed);
        assert!(!app.seed_resume_active, "启动失败必须放行串行闸");
        assert!(app.pending_seed_resume.is_empty());
        app.shutdown().await;
    }

    #[tokio::test]
    async fn seed_resume_serializes_one_task_at_a_time() {
        // 多个待校验任务串行：首个已直启（闸关）时，其余等待。
        let mut app = make_app("seed-resume-serial");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-seedresume-serial");
        let path = write_torrent(&dir, "s1.torrent");
        let mut a = bt_task(21, &path);
        a.state = TaskState::Verifying;
        let mut b = bt_task(22, &path);
        b.state = TaskState::Verifying;
        app.tasks.push(a);
        app.tasks.push(b);
        app.pending_seed_resume.push(21);
        app.pending_seed_resume.push(22);
        app.tick_seed_resume().await;
        match recv_cmd(&mut spy_rx).await {
            Cmd::StartBt { spec } => assert_eq!(spec.id, 21),
            other => panic!("首个待校验任务应启动，实际: {other:?}"),
        }
        app.tick_seed_resume().await;
        assert_no_cmd(&mut spy_rx).await;
        assert_eq!(app.pending_seed_resume, vec![22], "串行闸期间第二个不启动");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn download_restart_without_sidecar_and_progress_sets_recheck_all() {
        // 十轮 BugD：下载态重启 + 无 sidecar + downloaded>0 → recheck_all。
        let mut app = make_app("recheck-flag");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-recheck-flag");
        let path = write_torrent(&dir, "r1.torrent");
        let mut t = bt_task(31, &path);
        t.state = TaskState::Queued;
        t.has_slot = true;
        t.save_dir = dir.to_string_lossy().into_owned();
        t.downloaded = 8;
        app.tasks.push(t);
        app.send_retry_start(31).await;
        match recv_cmd(&mut spy_rx).await {
            Cmd::StartBt { spec } => {
                assert_eq!(spec.id, 31);
                assert!(!spec.seeding);
                assert!(spec.recheck_all, "无 sidecar 且声称有进度 → 全量重校验");
            }
            other => panic!("下载态重试应发 StartBt，实际: {other:?}"),
        }
        assert_eq!(app.tasks[0].state, TaskState::Downloading);
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn fresh_download_without_progress_skips_recheck() {
        // 全新任务（downloaded=0）不触发全量重校验，直进下载。
        let mut app = make_app("recheck-fresh");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-recheck-fresh");
        let path = write_torrent(&dir, "r2.torrent");
        let mut t = bt_task(32, &path);
        t.state = TaskState::Queued;
        t.save_dir = dir.to_string_lossy().into_owned();
        app.tasks.push(t);
        app.tick_grant_and_start().await;
        match recv_cmd(&mut spy_rx).await {
            Cmd::StartBt { spec } => {
                assert!(!spec.recheck_all, "全新任务不重校验");
                assert!(!spec.seeding);
            }
            other => panic!("全新任务应发 StartBt，实际: {other:?}"),
        }
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn download_restart_with_sidecar_skips_recheck() {
        // sidecar 在位：沿用 sidecar 预填（快路径），不触发全量重校验。
        let mut app = make_app("recheck-sidecar");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-recheck-sidecar");
        let path = write_torrent(&dir, "r3.torrent");
        let mut t = bt_task(33, &path);
        t.state = TaskState::Queued;
        t.has_slot = true;
        t.save_dir = dir.to_string_lossy().into_owned();
        t.downloaded = 8;
        let sc_path = crate::model::namegen::sidecar_path_of(&t.save_dir, &t.name);
        crate::model::BtSidecar::build([0, 1])
            .save(&sc_path)
            .unwrap();
        app.tasks.push(t);
        app.send_retry_start(33).await;
        match recv_cmd(&mut spy_rx).await {
            Cmd::StartBt { spec } => {
                assert!(!spec.recheck_all, "sidecar 在位走快路径");
            }
            other => panic!("下载态重试应发 StartBt，实际: {other:?}"),
        }
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn seed_resume_prefers_persisted_info_bytes_over_deleted_torrent() {
        // 十轮 BugE：.torrent 文件被删后，做种重启经落库 info_bytes_b64
        // 自足恢复（qBt BT_backup 同源策略）。
        let mut app = make_app("seed-resume-info-bytes");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-seedresume-infobytes");
        let path = write_torrent(&dir, "gone.torrent");
        let bytes = std::fs::read(&path).unwrap();
        let meta = crate::bt::metainfo::TorrentMeta::parse(&bytes).unwrap();
        std::fs::remove_file(&path).unwrap();
        let mut t = bt_task(41, &path);
        t.state = TaskState::Verifying;
        use base64::Engine as _;
        t.bt.as_mut().unwrap().info_bytes_b64 =
            Some(base64::engine::general_purpose::STANDARD.encode(&meta.info_bytes));
        app.tasks.push(t);
        app.pending_seed_resume.push(41);
        app.tick_seed_resume().await;
        match recv_cmd(&mut spy_rx).await {
            Cmd::StartBt { spec } => {
                assert_eq!(spec.id, 41);
                assert!(spec.seeding, "种子文件已删仍应以做种模式启动");
                assert_eq!(spec.meta.infohash, meta.infohash);
            }
            other => panic!("落库 info_bytes 应自足启动，实际: {other:?}"),
        }
        assert_eq!(app.tasks[0].state, TaskState::Verifying);
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }
}

#[cfg(test)]
mod seed_countdown_tests {
    use tokio::sync::mpsc;

    use super::*;
    use crate::app::testutil::{assert_no_cmd, recv_cmd};
    use crate::engine::EngineHandle;

    fn make_app(tag: &str) -> App {
        crate::app::testutil::make_app_in("ezr-seed", tag)
    }

    fn seeding_bt(id: u32) -> crate::model::Task {
        let mut t = crate::model::Task::new_queued(
            id,
            "seed.bin".to_string(),
            crate::model::Protocol::Bt,
            "/tmp/a.torrent".to_string(),
            "/tmp".to_string(),
            4,
            3,
            None,
            crate::model::ProxyChoice::Direct,
            crate::model::unix_now(),
        );
        t.state = TaskState::Seeding;
        t.upload_speed = 4096.0;
        t.uploaded = 123_456;
        t.seed_left = 1800.0;
        t
    }

    #[tokio::test]
    async fn seed_countdown_decrements_only_while_seeding() {
        let mut app = make_app("seed-dec");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        let mut dl = seeding_bt(2);
        dl.state = TaskState::Downloading;
        dl.seed_left = 999.0;
        app.tasks.push(seeding_bt(1));
        app.tasks.push(dl);
        app.tick_seed_countdown(1.0);
        assert_eq!(app.tasks[0].seed_left, 1799.0, "做种中逐帧递减");
        assert_eq!(app.tasks[0].state, TaskState::Seeding, "未归零不转态");
        assert_eq!(
            app.tasks[1].seed_left, 999.0,
            "仅 Seeding 态递减，下载中任务不动"
        );
        assert_no_cmd(&mut spy_rx).await;
        app.shutdown().await;
    }

    #[tokio::test]
    async fn seed_countdown_zero_stops_seeding_to_completed() {
        let mut app = make_app("seed-zero");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        let mut t = seeding_bt(1);
        t.seed_left = 1.0;
        app.tasks.push(t);
        app.tick_seed_countdown(2.0);
        let t = &app.tasks[0];
        assert_eq!(
            t.state,
            TaskState::Completed,
            "倒计时归零 → 已完成（09-bt-engine-13 归零臂）"
        );
        assert_eq!(t.seed_left, 0.0, "归零清底");
        assert_eq!(t.upload_speed, 0.0, "上传速度归零");
        assert!(!t.has_slot, "释放槽位");
        assert!(
            app.toast
                .as_deref()
                .is_some_and(|m| m.contains("✓ 做种结束: seed.bin")),
            "归零 toast: {:?}",
            app.toast
        );
        match recv_cmd(&mut spy_rx).await {
            Cmd::StopSeed { id } => {
                assert_eq!(id, 1, "引擎收到停止做种（tracker stopped 载体）")
            }
            other => panic!("归零应发 StopSeed，实际: {other:?}"),
        }
        // 已离做种态：再次递减不重复触发（无第二条命令、状态不再变化）
        app.tick_seed_countdown(2.0);
        assert_eq!(app.tasks[0].state, TaskState::Completed);
        assert_no_cmd(&mut spy_rx).await;
        app.shutdown().await;
    }

    #[tokio::test]
    async fn full_tick_drives_seed_countdown() {
        let mut app = make_app("seed-tick-wire");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        app.tasks.push(seeding_bt(1));
        app.tick().await;
        assert!(
            app.tasks[0].seed_left < 1800.0,
            "主 tick 必须驱动做种倒计时递减（本轮缺口回归锁）: {}",
            app.tasks[0].seed_left
        );
        assert_eq!(app.tasks[0].state, TaskState::Seeding);
        assert_no_cmd(&mut spy_rx).await;
        app.shutdown().await;
    }

    #[tokio::test]
    async fn seed_exit_rule_share_ratio_only_arm_exits_by_ratio() {
        let mut app = make_app("seed-rule-ratio");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        app.cfg.seed_exit_rule = Some(crate::model::config::SeedExitRule {
            share_ratio_gt: Some(1.5),
            seeders_count_gt: None,
            seed_duration_m: None,
        });
        let mut t = seeding_bt(1);
        t.seed_left = f64::INFINITY;
        t.seed_elapsed = 600.0;
        t.total = 3_000_000;
        t.downloaded = 3_000_000;
        t.uploaded = 3_000_000;
        app.tasks.push(t);
        app.tick_seed_countdown(1.0);
        assert_eq!(
            app.tasks[0].state,
            TaskState::Seeding,
            "分享率 1.0 < 1.5 不退出"
        );
        app.tasks[0].uploaded = 4_500_000;
        app.tick_seed_countdown(1.0);
        assert_eq!(
            app.tasks[0].state,
            TaskState::Completed,
            "分享率达 1.5 即退出（时长臂未配置不参与）"
        );
        match recv_cmd(&mut spy_rx).await {
            Cmd::StopSeed { id } => assert_eq!(id, 1),
            other => panic!("rule 满足应发 StopSeed，实际: {other:?}"),
        }
        app.shutdown().await;
    }

    #[tokio::test]
    async fn seed_exit_rule_and_combination_and_x1_semantics() {
        let mut app = make_app("seed-rule-and");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        app.cfg.seed_exit_rule = Some(crate::model::config::SeedExitRule {
            share_ratio_gt: Some(0.5),
            seeders_count_gt: Some(2),
            seed_duration_m: None,
        });
        let mut t = seeding_bt(1);
        t.seed_left = f64::INFINITY;
        t.total = 1_000_000;
        t.downloaded = 1_000_000;
        t.uploaded = 1_000_000;
        t.seeders = 1;
        t.peers = 3;
        app.tasks.push(t);
        app.tick_seed_countdown(0.5);
        assert_eq!(
            app.tasks[0].state,
            TaskState::Seeding,
            "AND 判定：分享率满足但 x1 < 2 不退出"
        );
        app.tasks[0].seeders = 2;
        app.tick_seed_countdown(0.5);
        assert_eq!(
            app.tasks[0].state,
            TaskState::Completed,
            "x1（连接种子数）达 2 且分享率满足 → 退出"
        );
        match recv_cmd(&mut spy_rx).await {
            Cmd::StopSeed { id } => assert_eq!(id, 1),
            other => panic!("AND 满足应发 StopSeed，实际: {other:?}"),
        }
        app.shutdown().await;
    }

    #[tokio::test]
    async fn seed_exit_rule_duration_arm_uses_cumulative_elapsed() {
        let mut app = make_app("seed-rule-dur");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        app.cfg.seed_exit_rule = Some(crate::model::config::SeedExitRule {
            share_ratio_gt: None,
            seeders_count_gt: None,
            seed_duration_m: Some(1),
        });
        let mut t = seeding_bt(1);
        t.seed_left = f64::INFINITY;
        t.seed_elapsed = 50.0;
        app.tasks.push(t);
        app.tick_seed_countdown(5.0);
        assert_eq!(
            app.tasks[0].state,
            TaskState::Seeding,
            "累计 55s < 60s 不退出（default_seed_duration_m 失效，无 30 分钟倒计时）"
        );
        app.tick_seed_countdown(10.0);
        assert_eq!(
            app.tasks[0].state,
            TaskState::Completed,
            "累计时长 ≥ 60s 退出（跨暂停续走由注册表持久化）"
        );
        match recv_cmd(&mut spy_rx).await {
            Cmd::StopSeed { id } => assert_eq!(id, 1),
            other => panic!("时长臂满足应发 StopSeed，实际: {other:?}"),
        }
        app.shutdown().await;
    }

    #[tokio::test]
    async fn seed_exit_rule_active_disables_default_countdown() {
        let mut app = make_app("seed-rule-no-countdown");
        let (spy_tx, mut spy_rx) = mpsc::channel::<Cmd>(8);
        app.engine = EngineHandle::from_sender(spy_tx);
        app.cfg.seed_exit_rule = Some(crate::model::config::SeedExitRule {
            share_ratio_gt: Some(9.9),
            seeders_count_gt: None,
            seed_duration_m: None,
        });
        let mut t = seeding_bt(1);
        t.seed_left = 1.0;
        t.total = 1_000_000;
        t.downloaded = 1_000_000;
        t.uploaded = 0;
        app.tasks.push(t);
        app.tick_seed_countdown(5.0);
        assert_eq!(
            app.tasks[0].state,
            TaskState::Seeding,
            "rule 生效臂不跑 default 倒计时（旧 seed_left 不驱动退出）"
        );
        assert!(app.tasks[0].seed_left > 0.0, "seed_left 不被递减");
        assert_no_cmd(&mut spy_rx).await;
        app.shutdown().await;
    }
}

fn apply_speed_pair(t: &mut crate::model::Task, v: Option<&(f64, f64)>) {
    match v {
        Some(&(down, up)) => {
            t.upload_speed = up;
            if t.state == TaskState::Downloading {
                t.speed = down;
            }
        }
        None => {
            t.upload_speed = 0.0;
            if t.state == TaskState::Downloading {
                t.speed = 0.0;
            }
        }
    }
}
