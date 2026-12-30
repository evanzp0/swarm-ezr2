use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};

use reqwest::header::{IF_RANGE, RANGE};
use reqwest::Response;

use super::*;
use crate::engine::fault::{self, Error as Fault};
use crate::engine::planner::{Claim, WorkerId};
use crate::engine::ConnActivity;

fn retire(hub: &Hub, id: WorkerId, others: bool, e: Fault) -> Result<(), Fault> {
    let reason = to_failure(&e).reason;
    hub.conn(id, |c| c.activity = ConnActivity::Retrying(reason));
    hub.drop_conn(id);
    if others {
        Ok(())
    } else {
        Err(e)
    }
}

pub(super) fn request_end(hub: &Hub, id: WorkerId, from: u64) -> Option<u64> {
    let room = hub.with_planner(|p| p.room(id, from))?;
    Some(from + room)
}

pub(super) async fn worker(
    hub: Arc<Hub>,
    id: WorkerId,
    mut first: Option<(Response, SharedEndpoint)>,
    net_stop: StopTok,
    task_stop: StopTok,
) -> Result<(), Fault> {
    let mut after = None;
    let mut failures = 0u32;
    let mut at_last_failure = 0u64;
    let mut ep_wake = hub.ep_wake_receiver();
    loop {
        if task_stop.stopped() || net_stop.stopped() {
            hub.with_planner(|p| p.release(id));
            hub.drop_conn(id);
            return Err(Fault::Cancelled);
        }
        if id as usize > hub.quota_now() {
            hub.with_planner(|p| p.release(id));
            hub.drop_conn(id);
            return Ok(());
        }
        let Some(a) = hub.with_planner(|p| p.assign(id, after.take())) else {
            hub.drop_conn(id);
            return Ok(());
        };
        hub.conn_span.lock().expect("span 锁").insert(id, a.from);
        hub.conn(id, |c| {
            c.start = a.from;
            c.end = a.to;
            c.done = 0;
            c.activity = ConnActivity::Connecting;
        });
        if first.is_none() && hub.ranges.load(Ordering::SeqCst) == fault::RANGES_NO {
            hub.with_planner(|p| p.release(id));
            return if hub.with_planner(|p| p.holds(1)) {
                hub.drop_conn(id);
                Ok(())
            } else {
                Err(Fault::NoRanges)
            };
        }
        let whole = first.is_some();
        let overlap = if whole {
            0
        } else {
            a.written.min(VERIFY_OVERLAP)
        };
        let result = match first.take() {
            Some((body, body_ep)) if a.from == 0 => {
                let to = request_end(&hub, id, 0).unwrap_or(a.to);
                receive_all(
                    &hub,
                    id,
                    Some(body),
                    body_ep,
                    0,
                    to,
                    0,
                    whole,
                    &net_stop,
                    &task_stop,
                )
                .await
            }
            Some(_) => Err(Fault::BadRange(
                "probe segment no longer starts at 0".into(),
            )),
            None => {
                let to = request_end(&hub, id, a.from).unwrap_or(a.to);
                receive_all(
                    &hub,
                    id,
                    None,
                    hub.ep_snapshot(),
                    a.from,
                    to,
                    overlap,
                    whole,
                    &net_stop,
                    &task_stop,
                )
                .await
            }
        };
        match result {
            Ok(Some(end)) => {
                failures = 0;
                after = Some(end);
            }
            Ok(None) => {
                hub.with_planner(|p| p.release(id));
            }
            Err(Fault::NoRanges) => {
                hub.with_planner(|p| p.release(id));
                return if hub.with_planner(|p| p.make_single(1) || p.holds(1)) {
                    hub.drop_conn(id);
                    Ok(())
                } else {
                    Err(Fault::NoRanges)
                };
            }
            Err(e) => {
                hub.with_planner(|p| p.release(id));
                if e.is_fatal() {
                    if !matches!(e, Fault::Cancelled) {
                        let reason = to_failure(&e).reason;
                        hub.conn(id, |c| c.activity = ConnActivity::Retrying(reason));
                    }
                    return Err(e);
                }
                if matches!(e, Fault::SlowConnection) {
                    continue;
                }
                let (working, receiving) =
                    hub.with_planner(|p| (p.active_workers(), p.receiving_workers()));
                let others = working > 0;
                if refused_capped(&hub, &e, others, working, receiving) {
                    hub.drop_conn(id);
                    return Ok(());
                }
                if e.link_dead() {
                    return retire(&hub, id, others, e);
                }
                let received = hub.conn_bytes_of(id);
                if received > at_last_failure {
                    failures = 0;
                }
                at_last_failure = received;
                failures += 1;
                if failures > fault::MAX_RETRIES {
                    let others = hub.with_planner(|p| p.active_workers()) > 0;
                    return retire(&hub, id, others, e);
                }
                let reason = to_failure(&e).reason;
                hub.conn(id, |c| c.activity = ConnActivity::Retrying(reason));
                retry_backoff(&hub, &task_stop, &mut ep_wake, failures, &e).await?;
            }
        }
    }
}

pub(super) async fn receive_all(
    hub: &Hub,
    id: WorkerId,
    mut body: Option<Response>,
    body_ep: SharedEndpoint,
    from: u64,
    to: u64,
    overlap: u64,
    whole: bool,
    net_stop: &StopTok,
    task_stop: &StopTok,
) -> Result<Option<u64>, Fault> {
    let (b, ep) = match body.take() {
        Some(b) => (b, body_ep),
        None => {
            let (b, ep) = request(hub, from - overlap, to, task_stop).await?;
            (b, ep)
        }
    };
    match receive(
        hub, id, b, ep, from, to, overlap, whole, net_stop, task_stop,
    )
    .await?
    {
        Received::Complete(end) => Ok(Some(end)),
        Received::Lost => Ok(None),
    }
}

async fn ep_reroute(ep: &watch::Receiver<SharedEndpoint>, body_ep: &SharedEndpoint) {
    let mut rx = ep.clone();
    rx.borrow_and_update();
    loop {
        let current = rx.borrow().clone();
        if current != *body_ep {
            return;
        }
        if rx.changed().await.is_err() {
            return;
        }
    }
}

pub(super) enum Received {
    Complete(u64),
    Lost,
}

pub(super) async fn request(
    hub: &Hub,
    from: u64,
    to: u64,
    task_stop: &StopTok,
) -> Result<(Response, SharedEndpoint), Fault> {
    let sent = hub
        .validators
        .lock()
        .expect("validators 锁")
        .if_range(hub.host.as_deref());
    let body_ep = hub.ep_snapshot();
    let client = hub.client();
    let req = with_if_range(
        identity_get(&client, &hub.url, &hub.cookies)
            .header(RANGE, format!("bytes={from}-{}", to - 1)),
        sent.as_ref(),
    );
    let resp = cancellable(task_stop, req.send()).await??;
    let status = resp.status();
    let head = resp.headers().clone();
    let len = resp.content_length();
    check_head_phase(hub, status, &head, sent.as_ref(), len, task_stop).await?;
    let verdict = classify_status(hub, status, sent.as_ref(), &head, len, resp).await;
    match verdict {
        Verdict::Fail(e) => Err(e),
        Verdict::Body(resp) => {
            range_reply_ok(from, to, &head, hub.size)?;
            Ok((resp, body_ep))
        }
    }
}

fn range_reply_ok(
    from: u64,
    to: u64,
    head: &reqwest::header::HeaderMap,
    expected_total: u64,
) -> Result<(), Fault> {
    let (start, _, total) = parse_content_range(head)?;
    if start != from || total.is_some_and(|t| t != expected_total) {
        return Err(Fault::BadRange(format!(
            "asked {from}-{}, got {start}..",
            to - 1
        )));
    }
    Ok(())
}

enum Verdict {
    Body(Response),
    Fail(Fault),
}

async fn check_head_phase(
    hub: &Hub,
    status: reqwest::StatusCode,
    head: &reqwest::header::HeaderMap,
    sent: Option<&String>,
    len: Option<u64>,
    task_stop: &StopTok,
) -> Result<(), Fault> {
    if got_web_page(hub, status, head) {
        return Err(Fault::GotWebPage);
    }
    if unproven_copy_needed(hub, status, sent, head, len) {
        await_digest(hub, task_stop).await?;
    }
    Ok(())
}

fn got_web_page(hub: &Hub, status: reqwest::StatusCode, head: &reqwest::header::HeaderMap) -> bool {
    status.is_success() && !hub.web_page_ok && is_web_page(head)
}

fn unproven_copy_needed(
    hub: &Hub,
    status: reqwest::StatusCode,
    sent: Option<&String>,
    head: &reqwest::header::HeaderMap,
    len: Option<u64>,
) -> bool {
    status.as_u16() == 200 && unproven_copy(hub, sent, head, len)
}

fn with_if_range(req: reqwest::RequestBuilder, sent: Option<&String>) -> reqwest::RequestBuilder {
    match sent {
        Some(v) => req.header(IF_RANGE, v.clone()),
        None => req,
    }
}

async fn classify_status(
    hub: &Hub,
    status: reqwest::StatusCode,
    sent: Option<&String>,
    head: &reqwest::header::HeaderMap,
    len: Option<u64>,
    resp: Response,
) -> Verdict {
    match status.as_u16() {
        206 if !digest_agrees(hub, sent.is_some(), head) => Verdict::Fail(Fault::FileChanged),
        206 => {
            hub.learn_ranges(true).await;
            Verdict::Body(resp)
        }
        200 => match copy_status_verdict(hub, sent, head, len).await {
            Some(v) => v,
            None => {
                hub.learn_ranges(false).await;
                Verdict::Fail(Fault::NoRanges)
            }
        },
        429 | 503 => Verdict::Fail(Fault::Throttled(status, retry_after_of(head))),
        _ => Verdict::Fail(Fault::Status(status)),
    }
}

async fn copy_status_verdict(
    hub: &Hub,
    sent: Option<&String>,
    head: &reqwest::header::HeaderMap,
    len: Option<u64>,
) -> Option<Verdict> {
    if per_node_etag(hub, sent, head, len) || copy_by_digest(hub, sent, head, len) {
        return Some(Verdict::Fail(Fault::RangesUnavailable));
    }
    if hub.ranges.load(Ordering::SeqCst) == fault::RANGES_YES {
        return Some(Verdict::Fail(range_verdict(hub, head, len)));
    }
    if other_version(hub, head) {
        return Some(Verdict::Fail(Fault::FileChanged));
    }
    None
}

fn range_verdict(hub: &Hub, head: &reqwest::header::HeaderMap, len: Option<u64>) -> Fault {
    if same_file(hub, head, len) {
        Fault::RangesUnavailable
    } else {
        Fault::FileChanged
    }
}

enum Gate {
    Chunk(Result<Option<bytes::Bytes>, reqwest::Error>),
    Skip,
    Quota,
    Stop,
    Ep,
}

fn refused_capped(hub: &Hub, e: &Fault, others: bool, working: usize, receiving: usize) -> bool {
    if !(e.refused() && others && !hub.reroute_guard_hot()) {
        return false;
    }
    let host = hub.host.clone().unwrap_or_default();
    let cap = hub.host_limits.refused(&host, receiving as u32);
    matches!(cap, Some(cap) if working as u32 >= cap)
}

async fn retry_backoff(
    hub: &Hub,
    task_stop: &StopTok,
    ep_wake: &mut watch::Receiver<SharedEndpoint>,
    failures: u32,
    e: &Fault,
) -> Result<(), Fault> {
    if let Some(delay) = fault::retry_wait(failures, e) {
        tokio::select! {
            out = cancellable(task_stop, tokio::time::sleep(delay)) => {
                out?;
            }
            _ = ep_wake.changed() => {}
        }
    }
    *ep_wake = hub.ep_wake_receiver();
    Ok(())
}

async fn recv_gate(
    hub: &Hub,
    id: WorkerId,
    body: &mut Response,
    body_ep: &SharedEndpoint,
    quota_rx: &mut watch::Receiver<usize>,
    net_stop: &StopTok,
    task_stop: &StopTok,
) -> Gate {
    tokio::select! {
        _ = either_stop(net_stop, task_stop) => Gate::Stop,
        _ = quota_rx.changed() => {
            if id as usize > hub.quota_now() {
                Gate::Quota
            } else {
                Gate::Skip
            }
        }
        _ = ep_reroute(&hub.ep, body_ep) => Gate::Ep,
        n = body.chunk() => Gate::Chunk(n),
    }
}

enum VerifyOutcome {
    Sliced(bytes::Bytes, u64),
    Changed,
    Io(Fault),
}

async fn verify_chunk(hub: &Hub, chunk: bytes::Bytes, from: u64, verify: u64) -> VerifyOutcome {
    if verify == 0 {
        return VerifyOutcome::Sliced(chunk, verify);
    }
    let k = verify.min(chunk.len() as u64);
    let (file, at) = (hub.file.clone(), from - verify);
    let disk = match tokio::task::spawn_blocking(move || read_at(&file, at, k as usize))
        .await
        .expect("reader panicked")
    {
        Ok(d) => d,
        Err(e) => return VerifyOutcome::Io(Fault::from(e)),
    };
    if disk[..] != chunk[..k as usize] {
        return VerifyOutcome::Changed;
    }
    VerifyOutcome::Sliced(chunk.slice(k as usize..), verify - k)
}

enum Halt {
    Stop,
    Quota,
    Paid,
}

async fn pay_for_chunk(
    hub: &Hub,
    id: WorkerId,
    quota_rx: &mut watch::Receiver<usize>,
    want: u64,
    net_stop: &StopTok,
    task_stop: &StopTok,
) -> Halt {
    let paid = async {
        hub.task_dl.acquire(want).await;
        hub.global_dl.acquire(want).await;
    };
    tokio::select! {
        _ = either_stop(net_stop, task_stop) => Halt::Stop,
        _ = quota_rx.changed(), if id as usize > hub.quota_now() => Halt::Quota,
        _ = paid => Halt::Paid,
    }
}

fn claim_span(
    hub: &Hub,
    id: WorkerId,
    at: u64,
    want: u64,
    keep_reading: bool,
) -> Option<(u64, bool)> {
    hub.with_planner(|p| {
        let Claim::Granted(mut n) = p.claim(id, at, want) else {
            return None;
        };
        while keep_reading && n < want && p.absorb_next(id) {
            match p.claim(id, at + n, want - n) {
                Claim::Granted(m) => n += m,
                Claim::Lost => break,
            }
        }
        let full = room_full(p, id, at + n, keep_reading);
        Some((n, full))
    })
}

fn room_full(p: &mut Planner, id: WorkerId, end: u64, keep_reading: bool) -> bool {
    p.room(id, end) == Some(0) && !(keep_reading && p.absorb_next(id))
}

pub(super) async fn receive(
    hub: &Hub,
    id: WorkerId,
    mut body: Response,
    body_ep: SharedEndpoint,
    from: u64,
    to: u64,
    mut verify: u64,
    whole: bool,
    net_stop: &StopTok,
    task_stop: &StopTok,
) -> Result<Received, Fault> {
    hub.conn(id, |c| c.activity = ConnActivity::Receiving);
    let mut out = Writer::new(hub, id, from);
    let mut pace = Pace::new();
    let mut checked = Instant::now();
    let mut quota_rx = hub.quota.clone();
    loop {
        let gate = recv_gate(
            hub,
            id,
            &mut body,
            &body_ep,
            &mut quota_rx,
            net_stop,
            task_stop,
        )
        .await;
        let next = match gate {
            Gate::Skip => continue,
            Gate::Quota => {
                drop(body);
                out.finish(&mut pace).await?;
                return Ok(Received::Lost);
            }
            Gate::Ep => {
                drop(body);
                out.finish(&mut pace).await?;
                hub.mark_reroute();
                return Ok(Received::Lost);
            }
            Gate::Stop => {
                drop(body);
                out.finish(&mut pace).await?;
                return Err(Fault::Cancelled);
            }
            Gate::Chunk(n) => n,
        };
        let (ended, err, complete) = match next {
            Ok(Some(mut chunk)) => {
                match verify_chunk(hub, chunk, from, verify).await {
                    VerifyOutcome::Sliced(sliced, used) => {
                        verify = used;
                        chunk = sliced;
                    }
                    VerifyOutcome::Changed => {
                        out.finish(&mut pace).await?;
                        return Err(Fault::FileChanged);
                    }
                    VerifyOutcome::Io(e) => return Err(e),
                }
                let want = chunk.len() as u64;
                let halt = pay_for_chunk(hub, id, &mut quota_rx, want, net_stop, task_stop).await;
                match halt {
                    Halt::Quota => {
                        drop(body);
                        out.finish(&mut pace).await?;
                        return Ok(Received::Lost);
                    }
                    Halt::Stop => {
                        drop(body);
                        out.finish(&mut pace).await?;
                        return Err(Fault::Cancelled);
                    }
                    Halt::Paid => {}
                }
                let at = out.next();
                let keep_reading = whole && hub.ranges.load(Ordering::SeqCst) != fault::RANGES_YES;
                let claimed = claim_span(hub, id, at, want, keep_reading);
                let refund = |n: u64| {
                    hub.task_dl.refund(n);
                    hub.global_dl.refund(n);
                };
                let Some((n, full)) = claimed else {
                    refund(want);
                    out.finish(&mut pace).await?;
                    return Ok(Received::Lost);
                };
                if n < want {
                    refund(want - n);
                }
                if pace.received == 0 && n > 0 {
                    let now = hub.with_planner(|p| p.receiving_workers()) as u32;
                    hub.host_limits
                        .working(&hub.host.clone().unwrap_or_default(), now);
                }
                out.push(&chunk[..n as usize]);
                pace.received += n;
                hub.received.fetch_add(n, Ordering::Relaxed);
                if checked.elapsed() >= Duration::from_millis(500) {
                    checked = Instant::now();
                    note_best(hub, &pace);
                    if should_shed(hub, id, &pace, out.next()) {
                        out.finish(&mut pace).await?;
                        return Err(Fault::SlowConnection);
                    }
                }
                if full {
                    (false, None, None)
                } else {
                    match out.step(&mut pace).await? {
                        Some(end) => (false, None, Some(end)),
                        None => continue,
                    }
                }
            }
            Err(e) => (true, Some(Fault::from(e)), None),
            Ok(None) => (true, None, None),
        };
        let complete = match complete {
            Some(end) => Some(end),
            None => out.finish(&mut pace).await?,
        };
        match complete {
            Some(end) => {
                note_best(hub, &pace);
                if err.is_none() && out.pos >= to && !ended {
                    let _ = body.chunk().await;
                }
                return Ok(Received::Complete(end));
            }
            None if ended => return Err(err.unwrap_or(Fault::ShortBody)),
            None => {}
        }
    }
}
