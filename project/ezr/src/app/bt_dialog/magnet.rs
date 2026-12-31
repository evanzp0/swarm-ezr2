use crate::app::meta::MagnetDialogState;
use crate::app::{App, Dialog, DialogKind};
use crate::bt::metainfo::TorrentMeta;
use crate::model::{BtFile, Task, TaskState};
use crate::textfield::TextInput;

fn trackers_buf(text: &str) -> crate::multiline::MultiLineBuf {
    let mut tr = crate::multiline::MultiLineBuf::new();
    tr.set_text(text);
    tr
}

pub(super) fn magnet_same_target(ms: &MagnetDialogState, raw: &str) -> bool {
    if ms.link.raw == raw {
        return true;
    }
    match crate::bt::magnet::parse(raw) {
        crate::bt::magnet::MagnetParse::Valid(l) => l.btih_hex == ms.link.btih_hex,
        crate::bt::magnet::MagnetParse::Invalid => false,
    }
}

impl App {
    pub(crate) fn open_add_bt_dialog_with(&mut self, source: &str, meta: &TorrentMeta) {
        let files: Vec<BtFile> = meta
            .files
            .iter()
            .map(|f| BtFile {
                path: f.path.clone(),
                size: f.length,
                selected: true,
            })
            .collect();
        let trackers_prefill = Self::merge_trackers(&self.cfg.trackers, meta, &[])
            .0
            .join("\n");
        self.set_dialog(Dialog {
            kind: DialogKind::AddBt,
            dir: TextInput::with_value(
                self.cfg
                    .download_dir
                    .clone()
                    .unwrap_or_else(crate::model::config::default_download_dir),
            ),
            task_name: meta.name.clone(),
            torrent: TextInput::with_value(source),
            bt_tree: crate::app::bt_tree::bt_build_tree(
                &files
                    .iter()
                    .filter(|f| !f.is_pad_file())
                    .cloned()
                    .collect::<Vec<_>>(),
            ),
            trackers: trackers_buf(&trackers_prefill),
            ..self.prefill_dialog(self.cfg.bt_concurrency)
        });
    }

    pub(crate) fn open_modify_bt_dialog(&mut self) {
        let Some(t) = self.sel_task() else {
            self.set_toast("没有选中的任务");
            return;
        };
        if t.state == TaskState::Completed {
            self.set_toast("⚠ 已完成任务不可修改");
            return;
        }
        let (id, name, concurrency, proxy) = (t.id, t.name.clone(), t.concurrency, t.proxy.clone());
        let cur_down = t.max_download_speed;
        let cur_up = t.max_upload_speed;
        let (files, trackers_text, sequential_flag) = match t.bt.as_ref() {
            Some(b) => (b.files.clone(), b.trackers.join("\n"), b.sequential),
            None => (Vec::new(), String::new(), false),
        };

        let proxy_sel = self.proxy_selection_for(&proxy);

        self.set_dialog(Dialog {
            kind: DialogKind::ModifyBt,
            conns: TextInput::with_value(concurrency.to_string()),
            down_limit: TextInput::with_value(crate::app::dialogs::fmt_speed_limit(cur_down)),
            up_limit: TextInput::with_value(crate::app::dialogs::fmt_speed_limit(cur_up)),
            down_prefill: cur_down,
            up_prefill: cur_up,
            proxy_sel,
            sequential: sequential_flag,
            focus: Dialog::bt_list_focus(DialogKind::ModifyBt),
            task_name: name,
            task_id: Some(id),
            bt_tree: crate::app::bt_tree::bt_build_tree(
                &files
                    .iter()
                    .filter(|f| !f.is_pad_file())
                    .cloned()
                    .collect::<Vec<_>>(),
            ),
            bt_prog_files: files.clone(),
            trackers: trackers_buf(&trackers_text),
            ..Dialog::blank()
        });
    }

    pub(crate) fn modify_dialog_entry(&mut self) {
        if self
            .sel_task()
            .is_some_and(|t| t.protocol.is_bt() && t.state != TaskState::Completed)
        {
            self.open_modify_bt_dialog();
            return;
        }
        self.open_modify_dialog();
    }

    pub(crate) fn make_bt_spec(
        &self,
        t: &Task,
        meta: &TorrentMeta,
        seeding: bool,
        recheck_all: bool,
    ) -> crate::engine::BtSpec {
        let bt = t.bt.as_ref();
        crate::engine::BtSpec {
            id: t.id,
            source: t.url.clone(),
            meta: meta.clone(),
            save_dir: t.save_dir.clone(),
            name: t.name.clone(),
            files: bt.map(|b| b.files.clone()).unwrap_or_default(),
            trackers: bt.map(|b| b.trackers.clone()).unwrap_or_default(),
            concurrency: t.concurrency,
            proxy_endpoint: self.cfg.resolve_proxy(&t.proxy).0,
            seeding,
            recheck_all,
            trusted_done: t.done_blocks.clone(),
            upload_paused: bt.is_some_and(|b| b.upload_paused),
            max_download_speed: t.max_download_speed,
            max_upload_speed: t.max_upload_speed,
            tunables: crate::engine::BtTunables {
                peer_pipeline: self.cfg.peer_pipeline,
                upload_slots: self.cfg.upload_slots,
                idle_eviction_secs: self.cfg.idle_eviction_secs,
                connect_timeout_secs: self.cfg.connect_timeout_secs,
                handshake_timeout_secs: self.cfg.handshake_timeout_secs,
                request_timeout_secs: self.cfg.request_timeout_secs,
                requests_per_piece: self.cfg.requests_per_piece,
                rechoke_interval_secs: self.cfg.rechoke_interval_secs,
                optimistic_interval_secs: self.cfg.optimistic_interval_secs,
                progress_emit_min_interval_ms: self.cfg.progress_emit_min_interval_ms,
                tracker_numwant: self.cfg.tracker_numwant,
                peer_retry_base_secs: self.cfg.peer_retry_base_secs,
                peer_retry_cap_secs: self.cfg.peer_retry_cap_secs,
                tracker_backoff_start_secs: self.cfg.tracker_backoff_start_secs,
                tracker_backoff_cap_secs: self.cfg.tracker_backoff_cap_secs,
                udp_base_timeout_secs: self.cfg.udp_base_timeout_secs,
                udp_retries: self.cfg.udp_retries,
                leech_ban_minutes: self.cfg.leech_ban_minutes,
                use_dht: self.cfg.bt_use_dht && !self.cfg.bt_anonymous_mode,
                use_pex: self.cfg.bt_use_pex && !self.cfg.bt_anonymous_mode,
                use_lsd: self.cfg.bt_use_lsd && !self.cfg.bt_anonymous_mode,
                super_seeding: self.cfg.bt_super_seeding,
                anonymous: self.cfg.bt_anonymous_mode,
                use_upnp: self.cfg.bt_upnp && !self.cfg.bt_anonymous_mode,
                use_natpmp: self.cfg.bt_natpmp && !self.cfg.bt_anonymous_mode,
                transports: {
                    use crate::model::bt::PeerTransport;
                    let tcp = self
                        .cfg
                        .peer_connection_protocol
                        .iter()
                        .any(|s| PeerTransport::parse(s) == Some(PeerTransport::Tcp));
                    let utp = self
                        .cfg
                        .peer_connection_protocol
                        .iter()
                        .any(|s| PeerTransport::parse(s) == Some(PeerTransport::Utp));
                    let webrtc = self
                        .cfg
                        .peer_connection_protocol
                        .iter()
                        .any(|s| PeerTransport::parse(s) == Some(PeerTransport::WebRtc));
                    crate::model::bt::PeerTransports { tcp, utp, webrtc }
                },
            },
            sequential: bt.is_some_and(|b| b.sequential),
        }
    }
}
