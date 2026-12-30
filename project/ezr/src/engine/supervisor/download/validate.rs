use reqwest::header::{HeaderMap, ETAG, LAST_MODIFIED};

use super::*;
use crate::engine::fault::Error as Fault;

#[derive(Clone, Default)]
pub(super) struct Validators {
    pub(super) etag: Option<String>,
    pub(super) etag_host: Option<String>,
    pub(super) last_modified: Option<String>,
    pub(super) digests: Vec<String>,
    pub(super) by_digest: bool,
}

impl Validators {
    pub(super) fn from_response(
        etag: Option<String>,
        last_modified: Option<String>,
        host: Option<&str>,
    ) -> Self {
        Validators {
            etag,
            etag_host: host.map(str::to_owned),
            last_modified,
            digests: Vec::new(),
            by_digest: false,
        }
    }

    pub(super) fn if_range(&self, host: Option<&str>) -> Option<String> {
        if let Some(etag) = &self.etag {
            let strong = !etag.starts_with("W/");
            let same_host = self.etag_host.as_deref().is_none_or(|h| Some(h) == host);
            if strong && same_host {
                return Some(etag.clone());
            }
        }
        self.last_modified.clone()
    }

    pub(super) fn same_digest(&self, theirs: &[String]) -> Option<bool> {
        let mut any = false;
        let mut same = false;
        for t in theirs {
            for o in &self.digests {
                if digest_kind(t) == digest_kind(o) {
                    any = true;
                    if t == o {
                        same = true;
                    }
                }
            }
        }
        any.then_some(same)
    }
}

pub(super) fn same_file(hub: &Hub, h: &HeaderMap, len: Option<u64>) -> bool {
    let v = hub.validators.lock().expect("validators 锁");
    let theirs = match v.if_range(hub.host.as_deref()) {
        None => return len == Some(hub.size),
        Some(ours) => {
            if Some(&ours) == v.etag.as_ref() {
                header_str(h, ETAG)
            } else {
                header_str(h, LAST_MODIFIED)
            }
        }
    };
    len == Some(hub.size) && theirs.is_some() && theirs == v.if_range(hub.host.as_deref())
}

pub(super) fn per_node_etag(
    hub: &Hub,
    sent: Option<&String>,
    h: &HeaderMap,
    len: Option<u64>,
) -> bool {
    let mut v = hub.validators.lock().expect("validators 锁");
    let sent_etag = sent.is_some_and(|s| s.starts_with('"'));
    let theirs = header_str(h, ETAG);
    let other_node = etag_other_node(hub, sent, theirs.as_deref());
    let same = sent_etag
        && other_node
        && len == Some(hub.size)
        && v.last_modified.is_some()
        && header_str(h, LAST_MODIFIED) == v.last_modified;
    if same {
        v.etag = None;
        v.etag_host = None;
    }
    same
}

fn etag_other_node(hub: &Hub, sent: Option<&String>, theirs: Option<&str>) -> bool {
    hub.advertised || (theirs.is_some() && theirs != sent.map(String::as_str))
}

pub(super) fn copy_by_digest(
    hub: &Hub,
    sent: Option<&String>,
    h: &HeaderMap,
    len: Option<u64>,
) -> bool {
    if !refused_if_range(hub, sent, h, len) {
        return false;
    }
    let mut v = hub.validators.lock().expect("validators 锁");
    if v.same_digest(&digests_of(h)) != Some(true) {
        return false;
    }
    if !v.by_digest {
        v.etag = None;
        v.etag_host = None;
        v.last_modified = None;
        v.by_digest = true;
    }
    true
}

pub(super) fn refused_if_range(
    hub: &Hub,
    sent: Option<&String>,
    h: &HeaderMap,
    len: Option<u64>,
) -> bool {
    let Some(sent) = sent else {
        return false;
    };
    let theirs = match sent.starts_with('"') {
        true => header_str(h, ETAG),
        false => header_str(h, LAST_MODIFIED),
    };
    theirs.as_deref() != Some(sent.as_str()) && len == Some(hub.size)
}

pub(super) fn other_version(hub: &Hub, h: &HeaderMap) -> bool {
    let v = hub.validators.lock().expect("validators 锁");
    v.same_digest(&digests_of(h)) == Some(false)
}

pub(super) fn unproven_copy(
    hub: &Hub,
    sent: Option<&String>,
    h: &HeaderMap,
    len: Option<u64>,
) -> bool {
    let v = hub.validators.lock().expect("validators 锁");
    v.digests.is_empty()
        && !v.by_digest
        && refused_if_range(hub, sent, h, len)
        && !digests_of(h).is_empty()
}

pub(super) async fn await_digest(hub: &Hub, task_stop: &StopTok) -> Result<(), Fault> {
    let learned = hub.digest_learned.notified();
    tokio::pin!(learned);
    learned.as_mut().enable();
    if !hub
        .validators
        .lock()
        .expect("validators 锁")
        .digests
        .is_empty()
    {
        return Ok(());
    }
    let _ = cancellable(task_stop, async {
        let _ = tokio::time::timeout(DIGEST_WAIT, learned).await;
    })
    .await;
    Ok(())
}

pub(super) fn digest_agrees(hub: &Hub, validated: bool, h: &HeaderMap) -> bool {
    let mut v = hub.validators.lock().expect("validators 锁");
    let theirs = digests_of(h);
    match v.same_digest(&theirs) {
        Some(same) => same,
        None if v.by_digest => false,
        None => {
            if validated && v.digests.is_empty() && !theirs.is_empty() {
                v.digests = theirs;
                hub.digest_learned.notify_waiters();
            }
            true
        }
    }
}
