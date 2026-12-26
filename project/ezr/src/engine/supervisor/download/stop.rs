use std::future::Future;
use std::sync::Arc;

use tokio::sync::watch;

use crate::engine::fault::Error as Fault;

#[derive(Clone)]
pub(super) struct StopTok {
    pub(super) tx: Arc<watch::Sender<bool>>,
    pub(super) rx: watch::Receiver<bool>,
}

impl StopTok {
    pub(super) fn new() -> Self {
        let (tx, rx) = watch::channel(false);
        Self {
            tx: Arc::new(tx),
            rx,
        }
    }

    pub(super) fn cancel(&self) {
        let _ = self.tx.send(true);
    }

    pub(super) fn stopped(&self) -> bool {
        *self.rx.borrow()
    }
}

pub(super) async fn stopped(tok: &StopTok) {
    let mut rx = tok.rx.clone();
    loop {
        if *rx.borrow() {
            return;
        }
        if rx.changed().await.is_err() {
            return;
        }
    }
}

pub(super) async fn either_stop(a: &StopTok, b: &StopTok) {
    tokio::select! {
        _ = stopped(a) => {}
        _ = stopped(b) => {}
    }
}

pub(super) async fn cancellable<F: Future>(tok: &StopTok, fut: F) -> Result<F::Output, Fault> {
    tokio::select! {
        _ = stopped(tok) => Err(Fault::Cancelled),
        out = fut => Ok(out),
    }
}

#[cfg(test)]
mod stop_tok_tests {
    use super::*;

    #[test]
    fn mut_stop_tok_cancel_is_visible_via_stopped() {
        let tok = StopTok::new();
        assert!(
            !tok.stopped(),
            "新建 token 未取消态（stopped→true mutant 必杀）"
        );
        tok.cancel();
        assert!(
            tok.stopped(),
            "cancel 后轮询态必须翻转（stopped→false 与 cancel 体替换 mutant 必杀）"
        );
    }
}
