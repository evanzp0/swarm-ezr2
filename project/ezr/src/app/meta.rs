use super::{App, Dialog, DialogKind};
use crate::bt::magnet::MagnetLink;
use crate::bt::metainfo::TorrentMeta;
use crate::bt::metasession::{MetaSessionHandle, MetaSessionSpec};
use crate::bt::tracker::PeerAddr;
use crate::model::bt::BtFile;

#[derive(Clone, Debug)]
pub(crate) struct MagnetDialogState {
    pub link: MagnetLink,
    pub info_bytes: Vec<u8>,
    pub seed_peers: Vec<PeerAddr>,
}

impl App {
    pub(crate) fn btih_task_exists(&self, btih_hex: &str) -> bool {
        self.tasks.iter().any(|t| {
            t.bt.as_ref()
                .and_then(|b| b.btih_hex.as_deref())
                .is_some_and(|h| h == btih_hex)
        })
    }

    pub(crate) fn magnet_session_active(&self, btih_hex: &str) -> bool {
        self.meta_open
            && self.meta_session.is_some()
            && crate::bt::tracker::hex_lower(&self.meta_btih) == btih_hex
    }

    pub(crate) fn open_magnet_meta(&mut self, link: &MagnetLink) {
        let btih_hex = link.btih_hex.clone();
        if self.btih_task_exists(&btih_hex)
            || self.tasks.iter().any(|t| {
                t.bt.as_ref()
                    .map(|b| b.magnet.as_deref() == Some(link.raw.as_str()))
                    .unwrap_or(false)
            })
        {
            self.open_error_window("该链接的任务已存在");
            return;
        }
        if self.magnet_session_active(&btih_hex) {
            self.open_error_window("该链接的任务已存在");
            return;
        }
        if self.meta_open {
            self.close_magnet_meta();
        }
        self.meta_magnet = link.raw.clone();
        self.meta_btih = link.btih;
        self.meta_conns = 0;
        self.meta_pieces = 0;
        self.meta_total = 0;
        self.meta_seed_peers = Vec::new();
        self.meta_open = true;
        self.meta_pos = None;
        self.meta_drag = None;
        self.meta_area = None;
        self.meta_btn_rect = None;
        let mut trs: Vec<String> = link.tr.clone();
        for t in &self.cfg.trackers {
            if !trs.contains(t) {
                trs.push(t.clone());
            }
        }
        let tun = crate::engine::tunables_from_config(&self.cfg);
        let spec = MetaSessionSpec {
            btih: link.btih,
            trackers: trs,
            seed_peers: Vec::new(),
            listen_port: self.engine.listen_port(),
            tun,
        };
        let dht = self.engine.dht();
        let lsd = self.engine.lsd();
        let (tx, rx) = tokio::sync::mpsc::channel::<crate::bt::metasession::MetaEvent>(64);
        let handle = MetaSessionHandle::spawn(spec, dht, lsd, tx);
        self.meta_session = Some(handle);
        self.meta_evt_rx = rx;
    }

    pub(crate) fn close_magnet_meta(&mut self) {
        if let Some(h) = self.meta_session.take() {
            h.abort();
        }
        self.meta_open = false;
        self.meta_area = None;
        self.meta_pos = None;
        self.meta_drag = None;
        self.meta_btn_rect = None;
        self.meta_conns = 0;
        self.meta_pieces = 0;
        self.meta_total = 0;
    }

    pub(crate) fn open_magnet_confirm_dialog(&mut self, magnet_raw: &str, meta: &TorrentMeta) {
        let files: Vec<BtFile> = meta
            .files
            .iter()
            .map(|f| BtFile {
                path: f.path.clone(),
                size: f.length,
                selected: true,
            })
            .collect();
        let trs: Vec<String> = parse_trs(magnet_raw);
        let (merged, _ignored) = App::merge_trackers(&self.cfg.trackers, meta, &trs);
        let trackers_prefill = merged.join("\n");
        self.set_dialog(Dialog {
            kind: DialogKind::AddBt,
            dir: crate::textfield::TextInput::with_value(
                self.cfg
                    .download_dir
                    .clone()
                    .unwrap_or_else(crate::model::config::default_download_dir),
            ),
            conns: crate::textfield::TextInput::with_value(self.cfg.bt_concurrency.to_string()),
            down_limit: crate::textfield::TextInput::with_value(super::dialogs::fmt_speed_limit(
                self.cfg.task_max_download_speed,
            )),
            up_limit: crate::textfield::TextInput::with_value(super::dialogs::fmt_speed_limit(
                self.cfg.task_max_upload_speed,
            )),
            down_prefill: self.cfg.task_max_download_speed,
            up_prefill: self.cfg.task_max_upload_speed,
            proxy_sel: self.default_proxy_sel,
            task_name: meta.name.clone(),
            torrent: crate::textfield::TextInput::with_value(magnet_raw),
            bt_magnet: magnet_dialog_state(magnet_raw, meta, &self.meta_seed_peers),
            bt_tree: super::bt_tree::bt_build_tree(&files),
            trackers: trackers_buf_from(&trackers_prefill),
            ..Dialog::blank()
        });
    }

    pub(crate) fn on_meta_key(&mut self, code: crossterm::event::KeyCode) {
        match code {
            crossterm::event::KeyCode::Esc => self.close_magnet_meta(),
            crossterm::event::KeyCode::Char('q') | crossterm::event::KeyCode::Char('Q') => {
                self.quit = true
            }
            _ => {}
        }
    }
}

fn trackers_buf_from(s: &str) -> crate::multiline::MultiLineBuf {
    let mut b = crate::multiline::MultiLineBuf::new();
    b.set_text(s);
    b
}

fn parse_trs(magnet_raw: &str) -> Vec<String> {
    if let crate::bt::magnet::MagnetParse::Valid(l) = crate::bt::magnet::parse(magnet_raw) {
        l.tr
    } else {
        Vec::new()
    }
}

fn magnet_dialog_state(
    magnet_raw: &str,
    meta: &TorrentMeta,
    seed_peers: &[PeerAddr],
) -> Option<MagnetDialogState> {
    if let crate::bt::magnet::MagnetParse::Valid(link) = crate::bt::magnet::parse(magnet_raw) {
        Some(MagnetDialogState {
            info_bytes: meta.info_bytes.clone(),
            link,
            seed_peers: seed_peers.to_vec(),
        })
    } else {
        None
    }
}
