use super::dialog_keys::CAP_TEXT;
use super::meta::MagnetDialogState;
use super::{App, Dialog, DialogKind};
use crate::bt::metainfo::TorrentMeta;
use crate::engine::Cmd;
use crate::model::{BtFile, BtTaskData, Protocol, Task, TaskState};
use crate::textfield::TextInput;

fn trackers_buf(text: &str) -> crate::multiline::MultiLineBuf {
    let mut tr = crate::multiline::MultiLineBuf::new();
    tr.set_text(text);
    tr
}

fn magnet_same_target(ms: &MagnetDialogState, raw: &str) -> bool {
    if ms.link.raw == raw {
        return true;
    }
    match crate::bt::magnet::parse(raw) {
        crate::bt::magnet::MagnetParse::Valid(l) => l.btih_hex == ms.link.btih_hex,
        crate::bt::magnet::MagnetParse::Invalid => false,
    }
}

impl Dialog {
    /// （仅 ModifyBt）文件树「下载进度」列数据（FR-02-03 v1.17/D109）：列值按**真实 done piece 分布**分摊——每文件取
    /// done_blocks 各 piece 与该文件全局字节范围的几何交集（与分块窗口 🟩
    /// 分布、引擎 recompute_downloaded 同源），替代旧的 downloaded 按文件序
    /// 顺序灌满（与 BT 乱序并行下载事实不符）。未选文件恒 0
    /// （FR-02-19 未选不落盘）；Σ 文件值 = 任务 downloaded；目录行聚合由渲染
    /// 层按路径前缀派生；任务不存在/无快照 → 空表（无列值）
    pub(crate) fn bt_progress_map(&self, tasks: &[Task]) -> Vec<(String, u64)> {
        let Some(id) = self.task_id else {
            return Vec::new();
        };
        let Some(t) = tasks.iter().find(|t| t.id == id) else {
            return Vec::new();
        };
        let Some(bt) = t.bt.as_ref() else {
            return Vec::new();
        };
        let exact =
            t.bt_file_bytes.len() == self.bt_prog_files.len() && !self.bt_prog_files.is_empty();
        if exact {
            return self
                .bt_prog_files
                .iter()
                .zip(t.bt_file_bytes.iter())
                .map(|(f, v)| (f.path.clone(), if f.selected { *v } else { 0 }))
                .collect();
        }
        let pl = u64::from(bt.piece_length).max(1);
        let mut done = t.done_blocks.clone();
        done.sort_unstable();
        done.dedup();
        let mut off = 0u64;
        self.bt_prog_files
            .iter()
            .map(|f| {
                let start = off;
                off += f.size;
                let end = off;
                let d = if f.selected && f.size > 0 {
                    let p0 = (start / pl) as u32;
                    let p1 = ((end - 1) / pl) as u32;
                    let lo = done.partition_point(|&p| p < p0);
                    let hi = done.partition_point(|&p| p <= p1);
                    done[lo..hi]
                        .iter()
                        .map(|&p| {
                            let ps = u64::from(p) * pl;
                            (ps + pl).min(end).saturating_sub(ps.max(start))
                        })
                        .sum()
                } else {
                    0
                };
                (f.path.clone(), d)
            })
            .collect()
    }

    /// 目录行聚合分母（仅 ModifyBt）：子树**选中**文件 size 合计（D109⑤ +
    /// qBittorrent content panel
    /// recalculateProgress 口径：Ignored（未选）子项 continue 剔除，不进分子
    /// 也不进分母（旧口径未选 size 计入分母 → 选中全满仍被稀释到 41.7%，
    /// 永远到不了 100%）。基准 = bt_prog_files 打开时快照勾选态（磁盘态）；
    /// 路径按目录前缀（`path/`）匹配；子树无选中文件 → 0（渲染层空分母臂 →
    /// 100%，qBt tSize==0 → progress 1.0）
    pub(crate) fn bt_dir_selected_size(&self, path: &str) -> u64 {
        let prefix = format!("{path}/");
        self.bt_prog_files
            .iter()
            .filter(|f| f.selected && f.path.starts_with(&prefix))
            .map(|f| f.size)
            .sum()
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
            bt_tree: super::bt_tree::bt_build_tree(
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
            down_limit: TextInput::with_value(super::dialogs::fmt_speed_limit(cur_down)),
            up_limit: TextInput::with_value(super::dialogs::fmt_speed_limit(cur_up)),
            down_prefill: cur_down,
            up_prefill: cur_up,
            proxy_sel,
            sequential: sequential_flag,
            focus: Dialog::bt_list_focus(DialogKind::ModifyBt),
            task_name: name,
            task_id: Some(id),
            bt_tree: super::bt_tree::bt_build_tree(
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

impl App {
    fn bt_trackers_char(&mut self, c: char) {
        if !c.is_control() {
            if let Some(d) = self.dialog.as_mut() {
                d.trackers.insert_char(c);
            }
        }
    }

    pub(crate) fn bt_trackers_newline(&mut self) {
        if !self.dialog.as_mut().is_some_and(|d| d.trackers.newline()) {
            self.set_toast(format!(
                "⚠ trackers 最多 {} 行",
                crate::multiline::MULTI_MAX_LINES
            ));
        }
    }

    pub(super) fn add_bt_dialog_enter(&mut self, focus: usize) {
        if focus == 6 {
            let d = self.dialog.as_mut().unwrap();
            d.proxy_open = true;
        } else if focus == 9 {
            self.dlg_confirm_add_bt(false);
        } else if focus == 10 {
            self.dlg_confirm_add_bt(true);
        } else if focus == 11 {
            self.dialog = None;
        } else {
            self.dlg_confirm_add_bt(false);
        }
    }

    pub(super) fn modify_bt_dialog_enter(&mut self, focus: usize) {
        if focus == 4 {
            let d = self.dialog.as_mut().unwrap();
            d.proxy_open = true;
        } else if focus == 7 {
            self.dlg_confirm_modify_bt();
        } else if focus == 8 {
            self.dialog = None;
        } else {
            self.dlg_confirm_modify_bt();
        }
    }

    pub(super) fn add_bt_dialog_char(&mut self, focus: usize, c: char) {
        match focus {
            0 => self.bt_torrent_char(c),
            1 => {
                if !c.is_control() {
                    let d = self.dialog.as_mut().unwrap();
                    d.dir.insert(&c.to_string(), CAP_TEXT);
                }
            }
            2 => self.bt_list_char(c),
            3 => {
                let d = self.dialog.as_mut().unwrap();
                super::dialog_keys::insert_conns_digit(d, c);
            }
            4 | 5 => self.bt_limit_char(4, focus, c),
            8 => self.bt_trackers_char(c),
            6 if c == ' ' => {
                let d = self.dialog.as_mut().unwrap();
                d.proxy_open = true;
            }
            _ if c == ' ' => self.dlg_activate_add_bt(focus),
            _ => {}
        }
    }

    pub(super) fn modify_bt_dialog_char(&mut self, focus: usize, c: char) {
        match focus {
            0 => self.bt_list_char(c),
            1 => {
                let d = self.dialog.as_mut().unwrap();
                super::dialog_keys::insert_conns_digit(d, c);
            }
            2 | 3 => self.bt_limit_char(2, focus, c),
            6 => self.bt_trackers_char(c),
            4 if c == ' ' => {
                let d = self.dialog.as_mut().unwrap();
                d.proxy_open = true;
            }
            _ if c == ' ' => self.dlg_activate_modify_bt(focus),
            _ => {}
        }
    }

    fn bt_torrent_char(&mut self, c: char) {
        if c.is_control() {
            return;
        }
        let d = self.dialog.as_mut().unwrap();
        if d.bt_magnet.is_some() {
            return;
        }
        d.torrent.insert(&c.to_string(), CAP_TEXT);
    }

    fn bt_limit_char(&mut self, down_focus: usize, focus: usize, c: char) {
        if c.is_control() {
            return;
        }
        let d = self.dialog.as_mut().unwrap();
        if focus == down_focus {
            super::dialog_keys::insert_limit(&mut d.down_limit, c);
        } else {
            super::dialog_keys::insert_limit(&mut d.up_limit, c);
        }
    }

    fn bt_list_char(&mut self, c: char) {
        let Some(d) = self.dialog.as_mut() else {
            return;
        };
        match c {
            ' ' => d.bt_toggle_cursor(),
            'a' | 'A' => d.bt_select_all(true),
            'n' | 'N' => d.bt_select_all(false),
            'i' | 'I' => d.bt_invert(),
            _ => {}
        }
    }

    pub(super) fn dlg_activate_add_bt(&mut self, btn: usize) {
        match btn {
            9 => self.dlg_confirm_add_bt(false),
            10 => self.dlg_confirm_add_bt(true),
            11 => self.dialog = None,
            _ => {}
        }
    }

    pub(super) fn dlg_activate_modify_bt(&mut self, btn: usize) {
        match btn {
            7 => self.dlg_confirm_modify_bt(),
            8 => self.dialog = None,
            _ => {}
        }
    }
}

impl App {
    pub(crate) fn merge_trackers(
        cfg: &[String],
        meta: &TorrentMeta,
        manual: &[String],
    ) -> (Vec<String>, Vec<String>) {
        let mut out: Vec<String> = Vec::new();
        let mut ignored: Vec<String> = Vec::new();
        for u in cfg {
            Self::merge_push(u, &mut out, &mut ignored);
        }
        if let Some(a) = meta.announce.as_ref() {
            Self::merge_push(a, &mut out, &mut ignored);
        }
        for u in &meta.announce_list {
            Self::merge_push(u, &mut out, &mut ignored);
        }
        for u in manual {
            Self::merge_push(u, &mut out, &mut ignored);
        }
        (out, ignored)
    }

    fn merge_push(raw: &str, out: &mut Vec<String>, ignored: &mut Vec<String>) {
        let s = raw.trim().to_string();
        if s.is_empty() {
            return;
        }
        if !Self::tracker_scheme_allowed(&s) {
            if !ignored.contains(&s) {
                ignored.push(s);
            }
            return;
        }
        if !out.contains(&s) {
            out.push(s);
        }
    }

    fn dedup_keep_order(items: Vec<String>) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for s in items {
            if !out.contains(&s) {
                out.push(s);
            }
        }
        out
    }

    fn tracker_scheme_allowed(line: &str) -> bool {
        let s = line.trim().to_lowercase();
        s.starts_with("http://")
            || s.starts_with("https://")
            || s.starts_with("ws://")
            || s.starts_with("wss://")
            || s.starts_with("udp://")
    }

    fn tracker_reject(lines: &[String]) -> Option<String> {
        lines
            .iter()
            .find(|l| !Self::tracker_scheme_allowed(l))
            .cloned()
    }

    fn reject_bad_trackers(&mut self, trackers: &[String], focus: usize) -> bool {
        let Some(bad) = Self::tracker_reject(trackers) else {
            return true;
        };
        let short: String = bad.trim().chars().take(44).collect();
        self.set_toast(format!(
            "⚠ 不支持的 tracker 协议（仅 http(s)/ws(s)/udp）：{short}"
        ));
        if let Some(d) = self.dialog.as_mut() {
            d.focus_field(focus);
        }
        false
    }

    fn bt_add_reject_input(&mut self) {
        self.set_toast("⚠ 请输入种子文件路径");
        if let Some(d) = self.dialog.as_mut() {
            d.focus_field(0);
        }
    }

    fn bt_add_reject_empty_files(&mut self) {
        self.set_toast("⚠ 请至少选择一个要下载的文件（空格勾选）");
        if let Some(d) = self.dialog.as_mut() {
            d.focus = Dialog::bt_list_focus(DialogKind::AddBt);
        }
    }

    fn bt_add_input(&mut self, raw_input: &str) -> Option<(Option<MagnetDialogState>, String)> {
        if raw_input.is_empty() {
            self.bt_add_reject_input();
            return None;
        }
        let magnet_state = self
            .dialog
            .as_ref()
            .and_then(|d| d.bt_magnet.as_ref())
            .filter(|ms| magnet_same_target(ms, raw_input))
            .cloned();
        if magnet_state.is_none() && raw_input.to_ascii_lowercase().starts_with("magnet:?") {
            self.bt_add_reject_input();
            return None;
        }
        let source = if magnet_state.is_some() {
            raw_input.to_string()
        } else {
            crate::model::config::normalize_save_dir(raw_input)
        };
        Some((magnet_state, source))
    }

    fn read_bt_meta(magnet_state: Option<&MagnetDialogState>, source: &str) -> Option<TorrentMeta> {
        if let Some(ms) = magnet_state {
            return TorrentMeta::from_info_bytes(&ms.info_bytes).ok();
        }
        let bytes = std::fs::read(source).ok()?;
        TorrentMeta::parse(&bytes).ok()
    }

    fn unique_task_name(&self, base: &str, dir: &str) -> String {
        let mut seq = 1u32;
        let mut n = base.to_string();
        while self.tasks.iter().any(|t| t.name == n && t.save_dir == dir) {
            n = format!("{base}.{seq}");
            seq += 1;
        }
        n
    }

    fn effective_trackers(&mut self, edited: Vec<String>, meta: &TorrentMeta) -> Vec<String> {
        if edited.is_empty() {
            let (merged, ignored) = Self::merge_trackers(&self.cfg.trackers, meta, &[]);
            if let Some(bad) = ignored.first() {
                let short: String = bad.chars().take(44).collect();
                self.set_toast(format!(
                    "⚠ 已忽略无效 tracker 条目（announce-list）：{short}"
                ));
            }
            merged
        } else {
            edited
        }
    }

    fn bt_add_reject_dup_btih(&mut self, magnet_state: Option<&MagnetDialogState>) -> bool {
        if let Some(ms) = magnet_state {
            if self.btih_task_exists(&ms.link.btih_hex) {
                self.open_error_window("该链接的任务已存在");
                return true;
            }
        }
        false
    }

    fn bt_add_done_toast(
        paused: bool,
        id: u32,
        name: &str,
        sel_cnt: usize,
        total_files: usize,
    ) -> String {
        if paused {
            format!("⏸ 已添加任务 #{id}: {name}（BT，{sel_cnt}/{total_files} 文件，已暂停，按空格开始）")
        } else {
            format!("✓ 已添加任务 #{id}: {name}（BT，已选 {sel_cnt}/{total_files} 文件）")
        }
    }

    pub(crate) fn dlg_confirm_add_bt(&mut self, paused: bool) {
        let raw_input = {
            let Some(d) = self.dialog.as_ref() else {
                return;
            };
            d.torrent.value.trim().to_string()
        };
        let Some((magnet_state, source)) = self.bt_add_input(&raw_input) else {
            return;
        };
        let (
            sel_cnt,
            total_files,
            files_tree_order,
            seq_flag,
            dir_raw,
            conns_raw,
            edited,
            down_prefill,
            up_prefill,
            down_raw,
            up_raw,
            proxy_sel,
        ) = {
            let Some(d) = self.dialog.as_ref() else {
                return;
            };
            let (sel_cnt, total_files) = d.bt_counts();
            (
                sel_cnt,
                total_files,
                d.bt_flatten(),
                d.sequential,
                d.dir.value.trim().to_string(),
                d.conns.value.trim().to_string(),
                Self::dedup_keep_order(d.trackers.trim_lines()),
                d.down_prefill,
                d.up_prefill,
                d.down_limit.value.clone(),
                d.up_limit.value.clone(),
                d.proxy_sel.min(self.proxy_options.len() - 1),
            )
        };
        if sel_cnt == 0 {
            self.bt_add_reject_empty_files();
            return;
        }

        let dir = self.resolve_confirm_dir(&dir_raw);

        if self.url_task_exists(&source) {
            self.open_error_window("该链接的任务已存在");
            return;
        }

        let Some(meta) = Self::read_bt_meta(magnet_state.as_ref(), &source) else {
            self.set_toast("⚠ 无法读取种子文件");
            return;
        };
        let files = files_in_metainfo_order(&meta.files, &files_tree_order);

        if self.bt_add_reject_dup_btih(magnet_state.as_ref()) {
            return;
        }

        let name = self.unique_task_name(&meta.name, &dir);

        let conns = conns_raw
            .parse::<usize>()
            .map(|v| v.clamp(1, 64))
            .unwrap_or(self.cfg.bt_concurrency);

        if !self.reject_bad_trackers(&edited, Dialog::trackers_focus_of(DialogKind::AddBt)) {
            return;
        }
        let max_down = super::dialogs::parse_speed_limit(&down_raw).unwrap_or(down_prefill);
        let max_up = super::dialogs::parse_speed_limit(&up_raw).unwrap_or(up_prefill);
        let trackers = self.effective_trackers(edited, &meta);

        let id = self.alloc_task_id();
        let proxy = self.proxy_options[proxy_sel].clone();
        let total = files
            .iter()
            .filter(|f| f.selected)
            .map(|f| f.size)
            .sum::<u64>()
            .max(1);

        let mut t = Task::new_queued(
            id,
            name.clone(),
            Protocol::Bt,
            source.clone(),
            dir,
            conns,
            self.cfg.max_retries,
            None,
            proxy,
            crate::model::unix_now(),
        );
        t.probed = true;
        t.total = total;
        t.name_locked = true;
        // 十轮 BugE（qBt BT_backup 自足策略）：任务创建时即固化 info 字典
        // （magnet = 元数据会话所得；.torrent = 种子文件 info 区精确切片），
        // 重启/恢复做种不再依赖原 .torrent 文件路径可读。
        let info_bytes_b64 = {
            use base64::Engine as _;
            base64::engine::general_purpose::STANDARD.encode(&meta.info_bytes)
        };
        t.bt = Some(BtTaskData {
            source: source.clone(),
            trackers,
            piece_length: meta.piece_length,
            files,
            upload_paused: false,
            sequential: seq_flag,
            magnet: magnet_state.as_ref().map(|ms| ms.link.raw.clone()),
            btih_hex: magnet_state.as_ref().map(|ms| ms.link.btih_hex.clone()),
            info_bytes_b64: Some(info_bytes_b64),
            private: meta.private,
            seed_peers: magnet_state
                .as_ref()
                .map(|ms| {
                    ms.seed_peers
                        .iter()
                        .take(512)
                        .map(|p| format!("{}:{}", p.ip, p.port))
                        .collect()
                })
                .unwrap_or_default(),
        });
        if paused {
            t.state = TaskState::Paused;
        }
        t.max_download_speed = max_down;
        t.max_upload_speed = max_up;
        self.register_new_task(t);

        let toast = Self::bt_add_done_toast(paused, id, &name, sel_cnt, total_files);
        self.set_toast(toast);
        self.save_registry();
    }

    pub(crate) fn dlg_confirm_modify_bt(&mut self) {
        let Some((idx, id)) = self.bt_modify_target() else {
            return;
        };
        let Some(d) = self.dialog.as_ref() else {
            return;
        };
        let (sel_cnt, _total_files) = d.bt_counts();
        if sel_cnt == 0 {
            self.set_toast("⚠ 请至少保留一个要下载的文件（空格勾选）");
            if let Some(d) = self.dialog.as_mut() {
                d.focus = Dialog::bt_list_focus(DialogKind::ModifyBt);
            }
            return;
        }
        let files_tree_order = d.bt_flatten();
        let base_order = self.tasks[idx]
            .bt
            .as_ref()
            .map(|b| b.files.clone())
            .unwrap_or_default();
        let files = files_in_metainfo_order(
            &base_order
                .iter()
                .map(|f| libtorrent::metainfo::TorrentFile {
                    path: f.path.clone(),
                    length: f.size,
                    attrs: Default::default(),
                    symlink_target: None,
                })
                .collect::<Vec<_>>(),
            &files_tree_order,
        );
        let seq_flag = d.sequential;
        let conns_raw = d.conns.value.trim().to_string();
        let trackers_lines = d.trackers.trim_lines();
        let down_raw = d.down_limit.value.trim().to_string();
        let up_raw = d.up_limit.value.trim().to_string();
        let proxy_sel = d.proxy_sel.min(self.proxy_options.len().saturating_sub(1));
        let proxy = self.proxy_options[proxy_sel].clone();
        if !self.reject_bad_trackers(
            &trackers_lines,
            Dialog::trackers_focus_of(DialogKind::ModifyBt),
        ) {
            return;
        }

        let Some((concurrency, new_down, new_up)) =
            self.bt_modify_parse_limits(idx, &conns_raw, &down_raw, &up_raw)
        else {
            return;
        };

        let state = self.tasks[idx].state;
        let new_total = new_total_of(&files);
        let old_files = self.tasks[idx]
            .bt
            .as_ref()
            .map(|b| b.files.clone())
            .unwrap_or_default();
        let old_trackers = self.tasks[idx]
            .bt
            .as_ref()
            .map(|b| b.trackers.clone())
            .unwrap_or_default();

        self.bt_modify_apply_fields(
            idx,
            concurrency,
            proxy,
            new_down,
            new_up,
            files.clone(),
            seq_flag,
            &trackers_lines,
            new_total,
        );
        let recalc = self.bt_modify_recalc_downloaded(idx);
        self.tasks[idx].downloaded = recalc;
        self.bt_modify_post_apply(idx, state, recalc, new_total, &old_files);
        let new_trackers = self.tasks[idx]
            .bt
            .as_ref()
            .map(|b| b.trackers.clone())
            .unwrap_or_default();
        let trackers_changed = new_trackers != old_trackers;
        self.dialog = None;

        self.bt_modify_spawn(
            idx,
            id,
            concurrency,
            seq_flag,
            new_trackers,
            trackers_changed,
            state,
        );

        self.set_toast(format!(
            "✓ BT 任务已更新：{}/{} 文件 · 共 {}（立即生效）",
            sel_cnt,
            self.tasks[idx]
                .bt
                .as_ref()
                .map(|b| b.files.len())
                .unwrap_or(0),
            crate::model::sizefmt::fmt_size(self.tasks[idx].total)
        ));
        self.save_registry();
    }

    fn bt_modify_target(&mut self) -> Option<(usize, u32)> {
        let idx = self.dialog_task_idx()?;
        let d = self.dialog.as_ref()?;
        Some((idx, d.task_id?))
    }

    fn bt_modify_parse_limits(
        &mut self,
        idx: usize,
        conns_raw: &str,
        down_raw: &str,
        up_raw: &str,
    ) -> Option<(usize, u64, u64)> {
        let concurrency = if conns_raw.is_empty() {
            self.tasks[idx].concurrency
        } else {
            conns_raw.parse::<usize>().unwrap_or(0).clamp(1, 64)
        };
        let new_down = self.parse_limit_field(down_raw, self.cfg.task_max_download_speed, 2)?;
        let new_up = self.parse_limit_field(up_raw, self.cfg.task_max_upload_speed, 3)?;
        Some((concurrency, new_down, new_up))
    }

    pub(super) fn parse_limit_field(
        &mut self,
        raw: &str,
        fallback: u64,
        focus: usize,
    ) -> Option<u64> {
        if raw.is_empty() {
            return Some(fallback);
        }
        match super::dialogs::parse_speed_limit(raw) {
            Some(v) => Some(v),
            None => {
                self.set_toast("⚠ 限速值非法（整数 B/s 或单位字符串，如 512 KiB/s）");
                if let Some(d) = self.dialog.as_mut() {
                    d.focus_field(focus);
                }
                None
            }
        }
    }

    fn bt_modify_apply_fields(
        &mut self,
        idx: usize,
        concurrency: usize,
        proxy: crate::model::ProxyChoice,
        new_down: u64,
        new_up: u64,
        files: Vec<BtFile>,
        seq_flag: bool,
        trackers_lines: &[String],
        new_total: u64,
    ) {
        let t = &mut self.tasks[idx];
        t.concurrency = concurrency;
        t.proxy = proxy;
        t.max_download_speed = new_down;
        t.max_upload_speed = new_up;
        if let Some(b) = t.bt.as_mut() {
            b.files = files;
            b.sequential = seq_flag;
            if !trackers_lines.is_empty() {
                b.trackers = trackers_lines.to_vec();
            }
        }
        t.total = new_total;
        t.downloaded = t.downloaded.min(new_total);
    }

    fn bt_modify_recalc_downloaded(&self, idx: usize) -> u64 {
        let t = &self.tasks[idx];
        match t.bt.as_ref() {
            Some(b) if t.bt_file_bytes.len() == b.files.len() => {
                bt_disk_selected_bytes(&t.bt_file_bytes, &t.save_dir, &b.files)
            }
            Some(b) => b.selected_bytes_of_pieces(&t.done_blocks),
            None => 0,
        }
    }

    fn bt_modify_post_apply(
        &mut self,
        idx: usize,
        state: TaskState,
        recalc: u64,
        new_total: u64,
        old_files: &[BtFile],
    ) {
        if state == TaskState::Seeding && recalc < new_total {
            let t = &mut self.tasks[idx];
            t.state = TaskState::Downloading;
            if let Some(b) = t.bt.as_mut() {
                b.upload_paused = true;
            }
        }
        if !matches!(state, TaskState::Downloading | TaskState::Seeding) {
            let save_dir = self.tasks[idx].save_dir.clone();
            let new_files = self.tasks[idx]
                .bt
                .as_ref()
                .map(|b| b.files.clone())
                .unwrap_or_default();
            crate::model::bt::delete_deselected_files(&save_dir, old_files, &new_files);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn bt_modify_spawn(
        &mut self,
        idx: usize,
        id: u32,
        concurrency: usize,
        seq_flag: bool,
        new_trackers: Vec<String>,
        trackers_changed: bool,
        state: TaskState,
    ) {
        let (endpoint, missing) = self.cfg.resolve_proxy(&self.tasks[idx].proxy);
        if missing {
            if let crate::model::ProxyChoice::Named(nm) = &self.tasks[idx].proxy {
                self.set_toast(format!("⚠ 引用的代理「{nm}」不存在，已按直连"));
            }
        }
        let running = matches!(state, TaskState::Downloading | TaskState::Seeding);
        if running {
            let sequential = seq_flag;
            let files = self.tasks[idx]
                .bt
                .as_ref()
                .map(|b| b.files.clone())
                .unwrap_or_default();
            let max_down = self.tasks[idx].max_download_speed;
            let max_up = self.tasks[idx].max_upload_speed;
            let engine = self.engine.clone();
            tokio::spawn(async move {
                engine
                    .send(Cmd::ReconfigureBt {
                        id,
                        concurrency,
                        files,
                        proxy_endpoint: endpoint,
                        max_download_speed: max_down,
                        max_upload_speed: max_up,
                        sequential,
                    })
                    .await;
            });
        }
        if trackers_changed && running {
            let engine = self.engine.clone();
            tokio::spawn(async move {
                engine
                    .send(Cmd::BtUpdateTrackers {
                        id,
                        trackers: new_trackers,
                    })
                    .await;
            });
        }
    }
}

#[must_use]
fn bt_disk_selected_bytes(bt_file_bytes: &[u64], save_dir: &str, files: &[BtFile]) -> u64 {
    let mut sum = 0u64;
    for (i, f) in files.iter().enumerate() {
        if !f.selected || f.size == 0 {
            continue;
        }
        let abs = format!("{save_dir}/{}", f.path);
        if std::path::Path::new(&abs).exists() {
            sum += bt_file_bytes[i].min(f.size);
        }
    }
    sum
}

#[must_use]
fn files_in_metainfo_order(
    meta_files: &[libtorrent::metainfo::TorrentFile],
    tree_files: &[BtFile],
) -> Vec<BtFile> {
    let sel: std::collections::HashMap<&str, bool> = tree_files
        .iter()
        .map(|f| (f.path.as_str(), f.selected))
        .collect();
    meta_files
        .iter()
        .map(|f| BtFile {
            path: f.path.clone(),
            size: f.length,
            selected: if f.is_pad_file() {
                false
            } else {
                sel.get(f.path.as_str()).copied().unwrap_or(true)
            },
        })
        .collect()
}

fn new_total_of(files: &[BtFile]) -> u64 {
    files
        .iter()
        .filter(|f| f.selected)
        .map(|f| f.size)
        .sum::<u64>()
        .max(1)
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyModifiers};

    use super::*;
    use crate::app::testutil::dialog;
    use crate::tests::support::{parse_torrent_at, write_announce_list_torrent, TORRENT_FILES};

    fn make_app(tag: &str) -> App {
        crate::app::testutil::make_app_in("ezr-btdlg", tag)
    }

    fn write_multi_torrent(dir: &std::path::Path, file_name: &str) -> String {
        write_announce_list_torrent(dir, file_name, Some(TORRENT_FILES))
    }

    fn parse_at(path: &str) -> TorrentMeta {
        parse_torrent_at(path)
    }

    #[test]
    fn merge_trackers_three_sources_dedup_in_order() {
        let meta = parse_at(&{
            let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-mt");
            write_multi_torrent(&dir, "m.torrent")
        });
        let (merged, ignored) = App::merge_trackers(
            &[
                "udp://cfg1/ann".into(),
                "udp://seed/ann".into(),
                "  ".into(),
            ],
            &meta,
            &["http://cfg2/ann".into(), "udp://manual/ann".into()],
        );
        assert_eq!(ignored, Vec::<String>::new(), "白名单内来源零忽略");
        assert_eq!(
            merged,
            vec![
                "udp://cfg1/ann",
                "udp://seed/ann",
                "udp://l1/ann",
                "http://cfg2/ann",
                "udp://manual/ann",
            ],
            "三来源合并：config → torrent(announce → announce-list) → 手输，精确去重保序"
        );
    }

    #[tokio::test]
    async fn confirm_bt_stores_absolute_url_for_relative_source() {
        let ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let tag = format!("rel-{}-{ms}", std::process::id());
        let dir = std::env::current_dir().unwrap().join(&tag);
        std::fs::create_dir_all(&dir).unwrap();
        let rel = format!("{tag}/ok.torrent");
        write_multi_torrent(&dir, "ok.torrent");
        let meta = parse_at(&dir.join("ok.torrent").to_string_lossy());
        let mut app = make_app("relurl");
        app.open_add_bt_dialog_with(&rel, &meta);
        app.dlg_confirm_add_bt(false);
        let t = app.tasks.iter().find(|t| t.protocol.is_bt()).unwrap();
        let expect = std::env::current_dir()
            .unwrap()
            .join(&tag)
            .join("ok.torrent");
        assert_eq!(
            t.url,
            expect.to_string_lossy(),
            "相对路径确认后 url = cwd 绝对路径（D63⑤）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_bt_stores_absolute_url_for_tilde_source() {
        let Some(dir) = crate::app::testutil::uniq_home_dir("tilde-url") else {
            return;
        };
        let path = write_multi_torrent(&dir, "ok.torrent");
        let dirname = dir.file_name().unwrap().to_string_lossy().to_string();
        let input = format!("~/{dirname}/ok.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("tildeurl");
        app.open_add_bt_dialog_with(&input, &meta);
        assert_eq!(
            app.dialog.as_ref().unwrap().torrent.value,
            input,
            "预填层不改写（所见即所输）"
        );
        app.dlg_confirm_add_bt(false);
        let t = app.tasks.iter().find(|t| t.protocol.is_bt()).unwrap();
        assert_eq!(t.url, path, "~ 路径确认后 url = 主目录展开绝对路径（D63⑤）");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_bt_dedup_uses_normalized_source() {
        let Some(dir) = crate::app::testutil::uniq_home_dir("dedup") else {
            return;
        };
        let path = write_multi_torrent(&dir, "ok.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("dedup");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        assert!(app.dialog.is_none(), "第一次确认成功");
        let tilde = format!("~/{}", dir.file_name().unwrap().to_string_lossy());
        let tilde = format!("{tilde}/ok.torrent");
        app.open_add_bt_dialog_with(&tilde, &meta);
        app.dlg_confirm_add_bt(false);
        assert!(
            app.err_open && app.err_msg == "该链接的任务已存在",
            "同来源不同写法（绝对 vs ~/）判重命中 → 错误窗口（bug25 文案）: {:?}",
            (app.err_open, app.err_msg)
        );
        assert_eq!(app.tasks.len(), 1, "未重复建任务");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn magnet_confirm_creates_task_directly_without_torrent_file() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-mgc");
        let path = write_multi_torrent(&dir, "m.torrent");
        let meta = parse_at(&path);
        let btih = crate::bt::tracker::hex_lower(&meta.infohash);
        let raw = format!("magnet:?xt=urn:btih:{btih}&dn=m");
        let mut app = make_app("mgc");
        app.open_magnet_confirm_dialog(&raw, &meta);
        assert!(
            app.dialog.as_ref().unwrap().bt_magnet.is_some(),
            "前置：磁力确认窗口携带内存元数据"
        );
        app.dlg_confirm_add_bt(false);
        assert!(
            app.dialog.is_none(),
            "立即下载 = 磁力确认直接建任务关窗（qBt 口径：元数据来自内存，不校验种子文件路径）: toast={:?}",
            app.toast
        );
        let t = app
            .tasks
            .iter()
            .find(|t| t.protocol.is_bt())
            .expect("磁力任务已创建");
        assert_eq!(
            t.url, raw,
            "任务来源 = 磁力链原样（不做路径 normalize，不被 cwd 拼接）"
        );
        let bt = t.bt.as_ref().expect("BT 数据已挂载");
        assert_eq!(bt.btih_hex.as_deref(), Some(btih.as_str()), "btih 落库");
        assert_eq!(bt.magnet.as_deref(), Some(raw.as_str()), "磁力链落库");
        use base64::Engine as _;
        let info = base64::engine::general_purpose::STANDARD
            .decode(bt.info_bytes_b64.as_deref().unwrap_or_default())
            .expect("info_bytes_b64 可解码");
        assert_eq!(info, meta.info_bytes, "窗口内存元数据原样随任务落库");
        assert!(
            !app.toast.as_deref().is_some_and(|m| m.contains("种子文件")),
            "确认链零路径类 toast: {:?}",
            app.toast
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn magnet_confirm_add_only_keeps_paused() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-mgp");
        let path = write_multi_torrent(&dir, "m.torrent");
        let meta = parse_at(&path);
        let btih = crate::bt::tracker::hex_lower(&meta.infohash);
        let raw = format!("magnet:?xt=urn:btih:{btih}&dn=m");
        let mut app = make_app("mgp");
        app.open_magnet_confirm_dialog(&raw, &meta);
        app.dlg_confirm_add_bt(true);
        assert!(
            app.dialog.is_none(),
            "仅添加 = 建任务关窗: toast={:?}",
            app.toast
        );
        let t = app
            .tasks
            .iter()
            .find(|t| t.protocol.is_bt())
            .expect("磁力任务已创建");
        assert_eq!(t.state, TaskState::Paused, "仅添加 = 已暂停（不占槽位）");
        assert_eq!(t.url, raw, "任务来源 = 磁力链原样");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn magnet_confirm_matches_by_btih_when_field_differs() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-mgb");
        let path = write_multi_torrent(&dir, "m.torrent");
        let meta = parse_at(&path);
        let btih = crate::bt::tracker::hex_lower(&meta.infohash);
        let raw = format!("magnet:?xt=urn:btih:{btih}&dn=m");
        let mut app = make_app("mgb");
        app.open_magnet_confirm_dialog(&raw, &meta);
        let raw2 = format!("magnet:?xt=urn:btih:{btih}&dn=renamed&tr=udp%3A%2F%2Ft1%2Fann");
        app.dialog.as_mut().unwrap().torrent.set(raw2.clone());
        app.dlg_confirm_add_bt(false);
        assert!(
            app.dialog.is_none(),
            "btih 等价输入复用窗口内存元数据建任务: toast={:?}",
            app.toast
        );
        let t = app
            .tasks
            .iter()
            .find(|t| t.protocol.is_bt())
            .expect("磁力任务已创建");
        assert_eq!(t.url, raw2, "任务来源 = 输入框当前磁力链");
        let bt = t.bt.as_ref().unwrap();
        assert_eq!(bt.btih_hex.as_deref(), Some(btih.as_str()), "btih 同链落库");
        assert_eq!(
            bt.magnet.as_deref(),
            Some(raw.as_str()),
            "元数据锚点 = 窗口打开时的链"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn magnet_input_without_dialog_metadata_still_rejected() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-mgx");
        let path = write_multi_torrent(&dir, "m.torrent");
        let meta = parse_at(&path);
        let btih = crate::bt::tracker::hex_lower(&meta.infohash);
        let raw = format!("magnet:?xt=urn:btih:{btih}&dn=m");
        let mut app = make_app("mgx");
        app.open_add_bt_dialog_with(&raw, &meta);
        assert!(
            app.dialog.as_ref().unwrap().bt_magnet.is_none(),
            "前置：无内存元数据"
        );
        app.dlg_confirm_add_bt(false);
        assert!(
            app.tasks.is_empty(),
            "无内存元数据的磁力不建任务（引擎磁力启动须携带元数据）"
        );
        assert_eq!(
            app.toast.as_deref(),
            Some("⚠ 请输入种子文件路径"),
            "磁力链接拦截文案对齐窗口入口语义（元数据窗口获取后再建任务）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn open_add_bt_prefills_real_metadata() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-open");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("open");
        app.open_add_bt_dialog_with(&path, &meta);
        let d = app.dialog.as_ref().unwrap();
        assert_eq!(d.kind, DialogKind::AddBt);
        assert_eq!(d.torrent.value, path);
        assert_eq!(d.task_name, "tor", "任务名 = info.name（D50）");
        assert_eq!(
            d.conns.value, "64",
            "并发预填 64（D48 口径默认 = bt_concurrency）"
        );
        assert_eq!(
            d.dir.value,
            crate::model::config::default_download_dir(),
            "保存到预填配置默认目录（D48）"
        );
        assert_eq!(d.bt_counts(), (2, 2));
        assert_eq!(d.bt_selected_bytes(), 12);
        assert_eq!(d.bt_row_count(), 1, "根层仅 tor 目录（默认收拢）");
        assert_eq!(
            d.trackers.trim_lines(),
            vec!["udp://seed/ann", "udp://l1/ann"],
            "trackers 预填 = .torrent 解析（announce → announce-list，无 config 时）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn open_add_bt_prefills_config_and_torrent_trackers() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-prefill");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("prefill");
        app.cfg.trackers = vec!["http://cfg-h/ann".into(), "udp://cfg1/ann".into()];
        app.open_add_bt_dialog_with(&path, &meta);
        let d = app.dialog.as_ref().unwrap();
        assert_eq!(
            d.trackers.trim_lines(),
            vec![
                "http://cfg-h/ann",
                "udp://cfg1/ann",
                "udp://seed/ann",
                "udp://l1/ann"
            ],
            "trackers 罗列 config + .torrent（config → announce → announce-list 去重保序）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    fn pad_meta_fixture() -> (TorrentMeta, Vec<u8>) {
        let d1: Vec<u8> = (0..40_000u32).map(|i| (i % 191) as u8).collect();
        let d2: Vec<u8> = (0..30_000u32).map(|i| (i % 223) as u8).collect();
        let input = libtorrent::mktorrent::MktInput {
            name: "ptor".into(),
            version: libtorrent::metainfo::MetaVersion::V1,
            piece_len: 64 * 1024,
            announce: Some("udp://127.0.0.1:1/ann".into()),
            announce_list: vec![],
            private: false,
            optimize_alignment: true,
            files: vec![
                libtorrent::mktorrent::MktFile {
                    rel: "a.bin".into(),
                    data: d1,
                },
                libtorrent::mktorrent::MktFile {
                    rel: "b.bin".into(),
                    data: d2,
                },
            ],
        };
        let out = libtorrent::mktorrent::build(&input).unwrap();
        (out.meta, out.bytes)
    }

    #[tokio::test]
    async fn bep47_add_dialog_tree_excludes_pad_and_confirm_marks_unselected() {
        let (meta, bytes) = pad_meta_fixture();
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-bep47-dlg");
        let tor = dir.join("pad.torrent");
        std::fs::write(&tor, &bytes).unwrap();
        let mut app = make_app("bep47add");
        app.open_add_bt_dialog_with(&tor.to_string_lossy(), &meta);
        let d = app.dialog.as_ref().expect("添加对话框应打开");
        let flatten = d.bt_flatten();
        assert_eq!(flatten.len(), 2, "树文件条目不含 pad");
        assert!(flatten.iter().all(|f| !f.is_pad_file()));
        app.dlg_confirm_add_bt(false);
        let t = app
            .tasks
            .iter()
            .find(|t| t.protocol.is_bt())
            .expect("任务已建");
        let bt = t.bt.as_ref().unwrap();
        assert_eq!(bt.files.len(), 3, "落库文件表保留 pad 条目（字节布局需要）");
        let pad = bt.files.iter().find(|f| f.is_pad_file()).unwrap();
        assert!(!pad.selected, "pad 条目强制未选（不可选择、不下载）");
        assert_eq!(pad.size, 25_536);
        assert_eq!(t.total, 70_000, "任务总量 = 真实文件字节（pad 不计入）");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bep47_modify_dialog_tree_excludes_pad_but_prog_keeps_full_list() {
        let (meta, _bytes) = pad_meta_fixture();
        let mut app = make_app("bep47mod");
        let mut t = Task::new_queued(
            4701,
            "ptor".into(),
            Protocol::Bt,
            "/tmp/pad.torrent".into(),
            crate::model::testenv::uniq_tmp_dir("ezr-bep47-mod-save")
                .to_string_lossy()
                .into_owned(),
            4,
            3,
            None,
            crate::model::ProxyChoice::Direct,
            crate::model::unix_now(),
        );
        t.total = 70_000;
        t.bt = Some(crate::model::BtTaskData {
            source: "/tmp/pad.torrent".into(),
            trackers: vec![],
            piece_length: meta.piece_length,
            files: meta
                .files
                .iter()
                .map(|f| BtFile {
                    path: f.path.clone(),
                    size: f.length,
                    selected: !f.is_pad_file(),
                })
                .collect(),
            ..crate::model::BtTaskData::default()
        });
        app.tasks.push(t);
        app.selected = 0;
        app.open_modify_bt_dialog();
        let d = app.dialog.as_ref().expect("修改对话框应打开");
        let flatten = d.bt_flatten();
        assert_eq!(flatten.len(), 2, "修改树文件条目排除 pad");
        assert!(flatten.iter().all(|f| !f.is_pad_file()));
        assert_eq!(
            d.bt_prog_files.len(),
            3,
            "bt_prog_files 保留全量（与引擎 bt_file_bytes 对齐）"
        );
        let map = d.bt_progress_map(&app.tasks);
        assert_eq!(map.len(), 3, "进度映射覆盖全量文件表");
        assert!(
            map.iter().any(|(p, v)| p.contains(".pad") && *v == 0),
            "pad 条目进度恒 0"
        );
        app.shutdown().await;
    }

    #[test]
    fn files_in_metainfo_order_maps_selection_by_path() {
        let meta_files: Vec<libtorrent::metainfo::TorrentFile> =
            [("a/x.txt", 8u64), ("b/y.bin", 8), ("a/z.txt", 8)]
                .iter()
                .map(|(p, l)| libtorrent::metainfo::TorrentFile {
                    path: (*p).into(),
                    length: *l,
                    attrs: Default::default(),
                    symlink_target: None,
                })
                .collect();
        let tree_flatten = [
            BtFile {
                path: "a/x.txt".into(),
                size: 8,
                selected: true,
            },
            BtFile {
                path: "a/z.txt".into(),
                size: 8,
                selected: true,
            },
            BtFile {
                path: "b/y.bin".into(),
                size: 8,
                selected: false,
            },
        ];
        let out = files_in_metainfo_order(&meta_files, &tree_flatten);
        let paths: Vec<&str> = out.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(
            paths,
            vec!["a/x.txt", "b/y.bin", "a/z.txt"],
            "落库序 = metainfo 序（目录交错时树序会重排，不得直接落树序）"
        );
        assert_eq!(
            out.iter().map(|f| f.selected).collect::<Vec<_>>(),
            vec![true, false, true],
            "勾选状态按 path 回映射"
        );
    }

    #[tokio::test]
    async fn confirm_add_bt_keeps_metainfo_order_with_interleaved_dirs() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-interleave");
        let path = crate::tests::support::write_announce_list_torrent(
            std::path::Path::new(&dir),
            "i.torrent",
            Some(&[("a/x.txt", 8), ("b/y.bin", 8), ("a/z.txt", 8)]),
        );
        let meta = parse_at(&path);
        let meta_paths: Vec<&str> = meta.files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(
            meta_paths,
            vec!["tor/a/x.txt", "tor/b/y.bin", "tor/a/z.txt"],
            "夹具必须为目录交错布局（树序 DFS 会把它重排为 tor/a/x,tor/a/z,tor/b/y）"
        );
        let mut app = make_app("interleave");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        assert!(app.dialog.is_none(), "确认后关闭");
        let files = app.tasks[0].bt.as_ref().unwrap().files.clone();
        let stored: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(
            stored,
            vec!["tor/a/x.txt", "tor/b/y.bin", "tor/a/z.txt"],
            "任务创建落库 = metainfo 序（PieceMap 字节布局锚定 metainfo）"
        );
        assert!(files.iter().all(|f| f.selected));
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_add_builds_task_with_merged_pool_and_engine_start() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-add");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("add");
        app.cfg.trackers = vec!["udp://cfg1/ann".into()];
        app.open_add_bt_dialog_with(&path, &meta);
        {
            let d = app.dialog.as_ref().unwrap();
            assert_eq!(
                d.trackers.trim_lines(),
                vec!["udp://cfg1/ann", "udp://seed/ann", "udp://l1/ann"],
                "打开即罗列 config + torrent trackers"
            );
        }
        app.dialog
            .as_mut()
            .unwrap()
            .trackers
            .set_text("udp://seed/ann\nudp://manual/ann");
        app.dlg_confirm_add_bt(false);
        assert!(app.dialog.is_none(), "确认后关闭");
        assert_eq!(app.tasks.len(), 1);
        let t = &app.tasks[0];
        assert_eq!(t.protocol, Protocol::Bt);
        assert_eq!(t.name, "tor", "名称 = info.name（D50）");
        assert!(t.probed && t.name_locked, "BT 无探测流程：元数据即权威");
        assert_eq!(t.total, 12, "total = 选中文件合计（D49 全选）");

        let b = t.bt.as_ref().unwrap();
        assert_eq!(b.source, path);
        assert_eq!(b.files.len(), 2);
        assert!(b.files.iter().all(|f| f.selected));
        assert_eq!(
            b.trackers,
            vec!["udp://seed/ann", "udp://manual/ann"],
            "编辑后面板内容即任务池：删掉的 config tracker 不回填、手输行纳入"
        );
        assert_eq!(t.state, TaskState::Queued, "非 paused = 等待中");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_add_paused_lands_paused_without_engine_start() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-pause");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("pause");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(true);
        let t = &app.tasks[0];
        assert_eq!(t.state, TaskState::Paused, "仅添加 = 已暂停（不占槽位）");
        assert!(
            app.toast
                .as_deref()
                .is_some_and(|m| m.starts_with("⏸ 已添加任务 #")),
            "paused toast：{:?}",
            app.toast
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_add_validation_chain() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-val");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("val");
        app.open_add_bt_dialog_with(&path, &meta);

        app.dialog.as_mut().unwrap().torrent.clear();
        app.dlg_confirm_add_bt(false);
        assert!(app.dialog.is_some(), "空来源不关窗");
        assert_eq!(app.dialog.as_ref().unwrap().focus, 0, "焦点回种子行");

        {
            let d = app.dialog.as_mut().unwrap();
            d.torrent.set(&path);
            d.bt_select_all(false);
        }
        app.dlg_confirm_add_bt(false);
        assert!(app.dialog.is_some());
        assert_eq!(app.dialog.as_ref().unwrap().focus, 2, "焦点回文件列表");

        app.dialog.as_mut().unwrap().bt_select_all(true);
        std::fs::remove_file(&path).unwrap();
        app.dlg_confirm_add_bt(false);
        assert!(app.dialog.is_some(), "解析失败不关窗");
        assert_eq!(app.toast.as_deref(), Some("⚠ 无法读取种子文件"));
        assert!(app.tasks.is_empty());
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_add_tilde_torrent_path_expands_home() {
        let Some(dir) = crate::app::testutil::uniq_home_dir("btdlg-tilde") else {
            return;
        };
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let dirname = dir.file_name().unwrap().to_string_lossy().to_string();
        let mut app = make_app("tilde");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dialog
            .as_mut()
            .unwrap()
            .torrent
            .set(format!("~/{dirname}/a.torrent").as_str());
        app.dlg_confirm_add_bt(false);
        assert_eq!(app.tasks.len(), 1, "~/ 路径展开后确认建任务");
        assert_eq!(
            app.tasks[0].url, path,
            "任务 url = 归一后绝对路径（v1.37/D63⑤：~ 展开主目录）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_add_empty_trackers_falls_back_to_auto_pool() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-fb");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("fallback");
        app.cfg.trackers = vec!["udp://cfg1/ann".into()];
        app.open_add_bt_dialog_with(&path, &meta);
        app.dialog.as_mut().unwrap().trackers.reset();
        app.dlg_confirm_add_bt(false);
        assert_eq!(app.tasks.len(), 1);
        assert_eq!(
            app.tasks[0].bt.as_ref().unwrap().trackers,
            vec!["udp://cfg1/ann", "udp://seed/ann", "udp://l1/ann"],
            "面板清空确认 = 回退 config + torrent 自动池（BT 任务不留空 tracker）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_add_duplicate_rejected() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-dup");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("dup");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        assert_eq!(app.tasks.len(), 1);
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        assert!(app.dialog.is_some(), "重复任务拒绝保持对话框");
        assert!(app.err_open, "重复任务 → 错误窗口（bug25 载体改判）");
        assert_eq!(app.err_msg, "该链接的任务已存在");
        assert_ne!(
            app.toast.as_deref(),
            Some("⚠ 任务已存在"),
            "toast 承载退役（成功 toast 不受影响）"
        );
        assert_eq!(app.tasks.len(), 1);
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_add_duplicate_different_dir_rejected() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-dup2");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("dup2");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        assert_eq!(app.tasks.len(), 1);
        let other = crate::model::config::normalize_save_dir("ezr-btdlg-dup2-other");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dialog.as_mut().unwrap().dir.value = other;
        app.dlg_confirm_add_bt(false);
        assert!(
            app.err_open && app.err_msg == "该链接的任务已存在",
            "同来源异目录也判重（bug27：任务按 URL 唯一，与保存目录无关），err={:?}",
            app.err_msg
        );
        assert!(app.dialog.is_some(), "重复任务拒绝保持对话框");
        assert_eq!(app.tasks.len(), 1, "判重命中不新增任务");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_add_duplicate_name_gets_seq_suffix() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-seq");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("seq");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        let path2 = write_multi_torrent(&dir, "b.torrent");
        app.open_add_bt_dialog_with(&path2, &meta);
        app.dlg_confirm_add_bt(false);
        assert_eq!(app.tasks.len(), 2);
        assert_eq!(
            app.tasks[1].name, "tor.1",
            "重名同目录 .1 递增（demo 口径）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn modify_dialog_entry_routes_bt_and_completed() {
        let mut app = make_app("route");
        app.modify_dialog_entry();
        assert_eq!(app.toast.as_deref(), Some("没有选中的任务"));

        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-route");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        app.selected = 0;
        app.modify_dialog_entry();
        assert_eq!(
            app.dialog.as_ref().unwrap().kind,
            DialogKind::ModifyBt,
            "BT 任务 → BT 修改框（FR-02-04③）"
        );
        let d = app.dialog.as_ref().unwrap();
        assert_eq!(d.focus, 0, "焦点落在文件列表");
        assert_eq!(d.task_name, "tor", "任务名静态行");
        assert_eq!(d.conns.value, "64", "并发预填当前值");
        assert!(
            d.trackers
                .trim_lines()
                .iter()
                .any(|i| i == "udp://seed/ann"),
            "trackers 预填任务当前池"
        );
        assert_eq!(d.bt_counts(), (2, 2), "文件树勾选状态保留");
        app.dialog = None;

        app.tasks[0].state = TaskState::Completed;
        app.filter = 1;
        app.selected = 0;
        app.modify_dialog_entry();
        assert!(app.dialog.is_none());
        assert_eq!(app.toast.as_deref(), Some("⚠ 已完成任务不可修改"));
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn modify_bt_invalid_upload_limit_toast_unified() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-uptoast");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("uptoast");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        app.selected = 0;
        app.modify_dialog_entry();
        app.dialog.as_mut().unwrap().up_limit.set("abc");
        app.dlg_confirm_modify_bt();
        assert_eq!(
            app.toast.as_deref(),
            Some("⚠ 限速值非法（整数 B/s 或单位字符串，如 512 KiB/s）"),
            "上传限速非法 toast 与下载字段同文案（08-modify-bt-08 v1.6）"
        );
        assert!(app.dialog.is_some(), "不关窗（非法不生效）");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_modify_writes_back_and_keeps_pool_on_empty() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-mod");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("mod");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);

        app.selected = 0;
        app.modify_dialog_entry();
        {
            let d = app.dialog.as_mut().unwrap();
            d.bt_select_all(false);
            d.bt_expand_cursor(true);
            d.bt_list_move(3);
            d.bt_toggle_cursor();
            d.trackers.reset();
        }
        app.dlg_confirm_modify_bt();
        assert!(app.dialog.is_none(), "确认后关闭");
        let t = &app.tasks[0];
        assert_eq!(t.total, 7, "total 重算 = 选中合计");
        assert_eq!(
            t.bt.as_ref()
                .unwrap()
                .files
                .iter()
                .filter(|f| f.selected)
                .count(),
            1
        );
        assert_eq!(
            t.bt.as_ref().unwrap().trackers,
            vec!["udp://seed/ann", "udp://l1/ann"],
            "trackers 空输入写回保留原池"
        );
        assert_eq!(app.tasks[0].downloaded, 0, "本例原 downloaded = 0");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_modify_bt_empty_limits_backfill_config_defaults() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-mod-empty");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("modempty");
        app.cfg.task_max_download_speed = 1_048_576;
        app.cfg.task_max_upload_speed = 262_144;
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        app.tasks[0].max_download_speed = 5120;
        app.tasks[0].max_upload_speed = 8192;
        app.selected = 0;
        app.modify_dialog_entry();
        {
            let d = app.dialog.as_mut().unwrap();
            d.down_limit.clear();
            d.up_limit.clear();
        }
        app.dlg_confirm_modify_bt();
        assert!(app.dialog.is_none(), "确认后关闭");
        assert_eq!(
            app.tasks[0].max_download_speed, 1_048_576,
            "清空确认 = 回填 config 任务级下载限速默认，而非保留旧值 5120"
        );
        assert_eq!(
            app.tasks[0].max_upload_speed, 262_144,
            "清空确认 = 回填 config 任务级上传限速默认，而非保留旧值 8192"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_modify_trackers_only_sends_hot_update_no_rebuild() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-hotupd");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("hotupd");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        app.selected = 0;
        app.tasks[0].state = TaskState::Downloading;

        let (spy_tx, mut spy_rx) = tokio::sync::mpsc::channel::<crate::engine::Cmd>(16);
        app.engine = crate::engine::EngineHandle::from_sender(spy_tx);

        app.modify_dialog_entry();
        {
            let d = app.dialog.as_mut().unwrap();
            let mut tr = d.trackers.trim_lines().join("\n");
            tr.push_str("\nudp://added/ann");
            d.trackers.set_text(&tr);
        }
        app.dlg_confirm_modify_bt();
        assert!(app.dialog.is_none(), "确认后关闭");
        assert_eq!(
            app.tasks[0].bt.as_ref().unwrap().trackers.last(),
            Some(&"udp://added/ann".to_string()),
            "新 tracker 已写入任务池（重开预填 = 新列表）"
        );

        let mut got = None;
        for _ in 0..4 {
            let c = tokio::time::timeout(std::time::Duration::from_millis(500), spy_rx.recv())
                .await
                .expect("应发出引擎命令")
                .expect("发送端存活");
            match c {
                crate::engine::Cmd::Reconfigure { .. } => continue,
                crate::engine::Cmd::ReconfigureBt { .. } => continue,
                other => {
                    got = Some(other);
                    break;
                }
            }
        }
        match got.expect("应发出 BtUpdateTrackers") {
            crate::engine::Cmd::BtUpdateTrackers { id, trackers } => {
                assert_eq!(id, app.tasks[0].id);
                assert_eq!(
                    trackers.last(),
                    Some(&"udp://added/ann".to_string()),
                    "热更新携带确认后的新列表"
                );
                assert!(trackers.iter().any(|i| i == "udp://seed/ann"));
            }
            other => panic!("纯 tracker 修改应发 BtUpdateTrackers，实际: {other:?}"),
        }
        let more = tokio::time::timeout(std::time::Duration::from_millis(150), spy_rx.recv()).await;
        assert!(
            more.is_err(),
            "不得重挂引擎（无 CancelBt/StartBt），实际: {:?}",
            more.ok().flatten()
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_modify_concurrency_only_sends_hot_reconfigure_no_restart() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-hotconns");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("hotconns");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        app.selected = 0;
        app.tasks[0].state = TaskState::Downloading;

        let (spy_tx, mut spy_rx) = tokio::sync::mpsc::channel::<crate::engine::Cmd>(16);
        app.engine = crate::engine::EngineHandle::from_sender(spy_tx);

        app.modify_dialog_entry();
        {
            let d = app.dialog.as_mut().unwrap();
            d.conns.set("8");
            d.conns.cursor_end();
        }
        app.dlg_confirm_modify_bt();
        assert!(app.dialog.is_none(), "确认后关闭");
        assert_eq!(app.tasks[0].concurrency, 8);

        let got = tokio::time::timeout(std::time::Duration::from_millis(500), spy_rx.recv())
            .await
            .expect("应发出引擎命令")
            .expect("发送端存活");
        match got {
            crate::engine::Cmd::ReconfigureBt {
                id,
                concurrency,
                files,
                proxy_endpoint,
                ..
            } => {
                assert_eq!(id, app.tasks[0].id);
                assert_eq!(concurrency, 8, "携带确认后的新并发");
                assert_eq!(
                    files.len(),
                    app.tasks[0].bt.as_ref().unwrap().files.len(),
                    "携带确认后的文件勾选全集"
                );
                assert!(proxy_endpoint.is_none(), "直连无端点");
            }
            other => panic!("只改并发应发 ReconfigureBt，实际: {other:?}"),
        }
        let more = tokio::time::timeout(std::time::Duration::from_millis(150), spy_rx.recv()).await;
        assert!(
            more.is_err(),
            "不得出现引擎重启（无 CancelBt/StartBt），实际: {:?}",
            more.ok().flatten()
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn seq_checkbox_space_enter_toggle_and_confirm_persists() {
        // FR-02-39：Space/Enter 于复选焦点翻转勾选（不确认不关窗）；确认随任务落库。
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-seq");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("seq-toggle");
        app.open_add_bt_dialog_with(&path, &meta);
        assert!(!app.dialog.as_ref().unwrap().sequential, "默认不勾选");
        for _ in 0..7 {
            app.on_key(KeyCode::Tab, KeyModifiers::NONE);
        }
        assert_eq!(app.dialog.as_ref().unwrap().focus, 7, "焦点环到复选项");
        app.on_key(KeyCode::Char(' '), KeyModifiers::NONE);
        assert!(app.dialog.as_ref().unwrap().sequential, "Space 翻转勾选");
        assert!(app.dialog.is_some(), "切换不关窗");
        app.on_key(KeyCode::Enter, KeyModifiers::NONE);
        assert!(!app.dialog.as_ref().unwrap().sequential, "Enter 再翻转");
        app.on_key(KeyCode::Char(' '), KeyModifiers::NONE);
        assert!(app.dialog.as_ref().unwrap().sequential, "回勾选准备确认");
        app.on_key(KeyCode::Tab, KeyModifiers::NONE);
        app.on_key(KeyCode::Tab, KeyModifiers::NONE);
        assert_eq!(
            app.dialog.as_ref().unwrap().focus,
            9,
            "Tab 两个焦点到立即下载"
        );
        app.on_key(KeyCode::Enter, KeyModifiers::NONE);
        assert!(app.dialog.is_none(), "立即下载按钮确认建任务");
        let t = &app.tasks[0];
        assert!(t.bt.as_ref().unwrap().sequential, "勾选随任务落库");
        let snap = crate::model::registry::Registry::from_tasks(&app.tasks);
        let raw = serde_json::to_string(&snap).unwrap();
        assert!(raw.contains("\"sequential\":true"), "注册表携带 sequential");
        let back: crate::model::registry::Registry = serde_json::from_str(&raw).unwrap();
        let restored = back.restore_tasks();
        assert!(
            restored[0].bt.as_ref().unwrap().sequential,
            "重启恢复保持勾选（FR-02-22）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_modify_toggles_sequential_and_engine_gets_flag() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-seqmod");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("seqmod");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        app.selected = 0;
        app.tasks[0].state = TaskState::Downloading;
        let (spy_tx, mut spy_rx) = tokio::sync::mpsc::channel::<crate::engine::Cmd>(16);
        app.engine = crate::engine::EngineHandle::from_sender(spy_tx);
        app.modify_dialog_entry();
        assert!(
            !app.dialog.as_ref().unwrap().sequential,
            "修改框预填既有任务口径（无字段默认不勾选）"
        );
        for _ in 0..5 {
            app.on_key(KeyCode::Tab, KeyModifiers::NONE);
        }
        assert_eq!(app.dialog.as_ref().unwrap().focus, 5, "焦点环到复选项");
        app.on_key(KeyCode::Char(' '), KeyModifiers::NONE);
        assert!(
            app.dialog.as_ref().unwrap().sequential,
            "ModifyBt 焦点 5 翻转"
        );
        app.dlg_confirm_modify_bt();
        assert!(app.tasks[0].bt.as_ref().unwrap().sequential, "确认立即落库");
        loop {
            let c = tokio::time::timeout(std::time::Duration::from_millis(500), spy_rx.recv())
                .await
                .expect("应发出引擎命令")
                .expect("发送端存活");
            match c {
                crate::engine::Cmd::ReconfigureBt { sequential, .. } => {
                    assert!(sequential, "引擎 ReconfigureBt 携带勾选状态");
                    break;
                }
                _ => continue,
            }
        }
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_modify_combined_sends_reconfigure_bt_plus_tracker_hot_update() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-hotcombo");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("hotcombo");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        app.selected = 0;
        app.tasks[0].state = TaskState::Downloading;
        let files_before = app.tasks[0].bt.as_ref().unwrap().files.len();

        let (spy_tx, mut spy_rx) = tokio::sync::mpsc::channel::<crate::engine::Cmd>(16);
        app.engine = crate::engine::EngineHandle::from_sender(spy_tx);

        app.modify_dialog_entry();
        {
            let d = app.dialog.as_mut().unwrap();
            d.conns.set("24");
            d.conns.cursor_end();
            d.proxy_sel = (d.proxy_sel + 1) % app.proxy_options.len();
            let mut tr = d.trackers.trim_lines().join("\n");
            tr.push_str("\nudp://combo/ann");
            d.trackers.set_text(&tr);
        }
        app.dlg_confirm_modify_bt();
        assert!(app.dialog.is_none(), "确认后关闭");
        assert_eq!(app.tasks[0].concurrency, 24);

        let mut got_reconf = None;
        let mut got_trackers = None;
        for _ in 0..6 {
            let c = tokio::time::timeout(std::time::Duration::from_millis(500), spy_rx.recv())
                .await
                .expect("应发出引擎命令")
                .expect("发送端存活");
            match c {
                crate::engine::Cmd::ReconfigureBt {
                    concurrency, files, ..
                } => got_reconf = Some((concurrency, files)),
                crate::engine::Cmd::BtUpdateTrackers { trackers, .. } => {
                    got_trackers = Some(trackers)
                }
                crate::engine::Cmd::CancelBt { .. } | crate::engine::Cmd::StartBt { .. } => {
                    panic!("组合修改不得触发引擎重启: {c:?}")
                }
                _ => {}
            }
            if got_reconf.is_some() && got_trackers.is_some() {
                break;
            }
        }
        let (concurrency, files) = got_reconf.expect("组合修改应发 ReconfigureBt");
        assert_eq!(concurrency, 24);
        assert_eq!(files.len(), files_before, "文件勾选未变时全集原样携带");
        let trackers = got_trackers.expect("trackers 变更应发 BtUpdateTrackers");
        assert_eq!(trackers.last(), Some(&"udp://combo/ann".to_string()));
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_modify_zero_selection_rejected() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-mod0");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("mod0");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        app.selected = 0;
        app.modify_dialog_entry();
        app.dialog.as_mut().unwrap().bt_select_all(false);
        app.dlg_confirm_modify_bt();
        assert!(app.dialog.is_some(), "0 选择拒绝保持对话框");
        assert_eq!(
            app.toast.as_deref(),
            Some("⚠ 请至少保留一个要下载的文件（空格勾选）")
        );
        assert_eq!(
            app.dialog.as_ref().unwrap().focus,
            0,
            "焦点回文件列表（ModifyBt = 0）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn make_bt_spec_maps_fields() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-spec");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("spec");
        app.cfg.task_max_download_speed = 1024;
        app.cfg.task_max_upload_speed = 2048;
        app.cfg.trackers = vec!["udp://cfg1/ann".into()];
        app.open_add_bt_dialog_with(&path, &meta);
        app.dialog.as_mut().unwrap().conns.set("7");
        app.dlg_confirm_add_bt(false);
        let t = &app.tasks[0];
        let spec = app.make_bt_spec(t, &meta, false, false);
        assert_eq!(spec.id, t.id);
        assert_eq!(spec.source, path);
        assert_eq!(spec.name, "tor");
        assert_eq!(spec.concurrency, 7);
        assert_eq!(spec.files.len(), 2);
        assert_eq!(spec.trackers.len(), 3, "config 1 + torrent 2（去重后）");
        assert!(!spec.seeding);
        assert_eq!(spec.max_download_speed, 1024);
        assert_eq!(spec.max_upload_speed, 2048);
        assert!(spec.proxy_endpoint.is_none(), "直连 = None");
        assert_eq!(spec.meta.infohash, meta.infohash);
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bt_confirm_normalizes_tilde_and_relative_dir() {
        let Some(home) = crate::model::config::home_dir() else {
            return;
        };
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-norm");
        let path = write_multi_torrent(&dir, "n.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("norm");
        app.open_add_bt_dialog_with(&path, &meta);
        if let Some(d) = app.dialog.as_mut() {
            d.dir.value = format!("~/ezr-bt-tilde-{}", std::process::id());
        }
        app.dlg_confirm_add_bt(false);
        assert_eq!(app.tasks.len(), 1, "任务创建");
        let expect = home
            .join(format!("ezr-bt-tilde-{}", std::process::id()))
            .to_string_lossy()
            .to_string();
        assert_eq!(
            app.tasks[0].save_dir, expect,
            "BT 保存到 ~ 展开为主目录绝对路径（FR-02-02 v1.4/D62）"
        );
        app.shutdown().await;

        let mut app2 = make_app("norm-rel");
        let cwd = std::env::current_dir().unwrap();
        app2.open_add_bt_dialog_with(&path, &meta);
        if let Some(d) = app2.dialog.as_mut() {
            d.dir.value = "ezr-bt-rel-test".to_string();
        }
        app2.dlg_confirm_add_bt(false);
        assert_eq!(app2.tasks.len(), 1, "任务创建");
        assert_eq!(
            app2.tasks[0].save_dir,
            cwd.join("ezr-bt-rel-test").to_string_lossy().to_string(),
            "BT 保存到相对路径按创建时 cwd 转绝对（D62）"
        );
        app2.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    // ---- 对话框按键/激活入口覆盖（cleaner 轮纯追加）----

    fn bt_node(name: &str, size: u64, selected: bool) -> crate::app::bt_tree::BtNode {
        crate::app::bt_tree::BtNode {
            name: name.to_string(),
            path: name.to_string(),
            is_dir: false,
            size,
            depth: 0,
            expanded: false,
            selected,
            partial: false,
            children: Vec::new(),
        }
    }

    #[tokio::test]
    async fn add_bt_dialog_enter_routes_focus() {
        let mut app = make_app("bt-enter-add");
        // focus=11：取消按钮关闭对话框
        app.dialog = Some(dialog(DialogKind::AddBt, 11));
        app.add_bt_dialog_enter(11);
        assert!(app.dialog.is_none(), "取消按钮关闭对话框");
        // focus=6：代理选择打开
        app.dialog = Some(dialog(DialogKind::AddBt, 6));
        app.add_bt_dialog_enter(6);
        assert!(app.dialog.as_ref().unwrap().proxy_open, "代理弹层打开");
        // focus=9 立即下载：已选文件 + 无效种子路径 → 读取失败 toast，对话框保留
        let mut d = dialog(DialogKind::AddBt, 9);
        d.torrent.set("/nonexistent/ezr-x.torrent");
        d.bt_tree = vec![bt_node("f1", 10, true)];
        app.dialog = Some(d);
        app.add_bt_dialog_enter(9);
        assert!(
            app.toast
                .as_deref()
                .is_some_and(|t| t.contains("无法读取种子")),
            "无效种子路径 → 读取失败 toast，toast={:?}",
            app.toast
        );
        // focus=8 trackers 字段：else 臂快捷确认（同款 toast，对话框保留）
        let mut d = dialog(DialogKind::AddBt, 8);
        d.torrent.set("/nonexistent/ezr-y.torrent");
        d.bt_tree = vec![bt_node("f1", 10, true)];
        app.dialog = Some(d);
        app.add_bt_dialog_enter(8);
        assert!(
            app.toast
                .as_deref()
                .is_some_and(|t| t.contains("无法读取种子")),
            "trackers 快捷确认同走确认链，toast={:?}",
            app.toast
        );
        app.shutdown().await;
    }

    #[tokio::test]
    async fn add_bt_dialog_char_routes_by_focus() {
        let mut app = make_app("bt-char-add");
        // focus=0：种子路径输入（控制字符被拒）
        app.dialog = Some(dialog(DialogKind::AddBt, 0));
        app.add_bt_dialog_char(0, '\x07');
        assert!(
            app.dialog.as_ref().unwrap().torrent.value.is_empty(),
            "控制字符不插入"
        );
        app.add_bt_dialog_char(0, 'a');
        assert_eq!(app.dialog.as_ref().unwrap().torrent.value, "a");
        // focus=2：文件列表快捷键 a 全选 / 空格翻转 cursor
        app.dialog.as_mut().unwrap().bt_tree =
            vec![bt_node("f1", 10, false), bt_node("f2", 20, false)];
        app.add_bt_dialog_char(2, 'A');
        assert!(
            app.dialog
                .as_ref()
                .unwrap()
                .bt_tree
                .iter()
                .all(|n| n.selected),
            "a 全选"
        );
        app.dialog.as_mut().unwrap().bt_cursor = 1;
        app.add_bt_dialog_char(2, ' ');
        assert!(
            !app.dialog.as_ref().unwrap().bt_tree[1].selected,
            "空格翻转 cursor 处选中态"
        );
        // focus=3：并发数字
        app.dialog = Some(dialog(DialogKind::AddBt, 3));
        app.add_bt_dialog_char(3, '5');
        assert_eq!(app.dialog.as_ref().unwrap().conns.value, "5");
        // focus=4/5：限速输入
        app.add_bt_dialog_char(4, '9');
        assert_eq!(app.dialog.as_ref().unwrap().down_limit.value, "9");
        app.add_bt_dialog_char(5, '3');
        assert_eq!(app.dialog.as_ref().unwrap().up_limit.value, "3");
        // focus=8：trackers 输入（FR-02-39 后 trackers 后移）
        app.add_bt_dialog_char(8, 'x');
        assert_eq!(
            app.dialog.as_ref().unwrap().trackers.lines[0].value,
            "x",
            "trackers 首行插入"
        );
        // focus=6：空格打开代理弹层
        app.dialog = Some(dialog(DialogKind::AddBt, 6));
        app.add_bt_dialog_char(6, ' ');
        assert!(app.dialog.as_ref().unwrap().proxy_open);
        app.shutdown().await;
    }

    #[tokio::test]
    async fn modify_bt_dialog_enter_routes_focus() {
        let mut app = make_app("bt-enter-mod");
        // focus=8：取消关闭
        app.dialog = Some(dialog(DialogKind::ModifyBt, 8));
        app.modify_bt_dialog_enter(8);
        assert!(app.dialog.is_none(), "取消按钮关闭修改对话框");
        // focus=4：代理打开
        app.dialog = Some(dialog(DialogKind::ModifyBt, 4));
        app.modify_bt_dialog_enter(4);
        assert!(app.dialog.as_ref().unwrap().proxy_open);
        // focus=7 确定：task_id 指向不存在任务 → 对话框关闭
        let mut d = dialog(DialogKind::ModifyBt, 7);
        d.task_id = Some(999);
        app.dialog = Some(d);
        app.modify_bt_dialog_enter(7);
        assert!(app.dialog.is_none(), "幽灵 task_id → 对话框关闭");
        // focus=6 trackers 字段：else 臂快捷确认（同款幽灵 task_id 行为）
        let mut d = dialog(DialogKind::ModifyBt, 6);
        d.task_id = Some(999);
        app.dialog = Some(d);
        app.modify_bt_dialog_enter(6);
        assert!(app.dialog.is_none(), "trackers 快捷确认同走确认链");
        app.shutdown().await;
    }

    #[tokio::test]
    async fn modify_bt_dialog_char_routes_by_focus() {
        let mut app = make_app("bt-char-mod");
        // focus=0：文件列表 i 反选
        app.dialog = Some(dialog(DialogKind::ModifyBt, 0));
        app.dialog.as_mut().unwrap().bt_tree =
            vec![bt_node("f1", 10, true), bt_node("f2", 20, true)];
        app.modify_bt_dialog_char(0, 'I');
        assert!(
            app.dialog
                .as_ref()
                .unwrap()
                .bt_tree
                .iter()
                .all(|n| !n.selected),
            "i 全部反选"
        );
        // focus=1：并发数字
        app.modify_bt_dialog_char(1, '4');
        assert_eq!(app.dialog.as_ref().unwrap().conns.value, "4");
        // focus=2/3：限速
        app.modify_bt_dialog_char(2, '8');
        assert_eq!(app.dialog.as_ref().unwrap().down_limit.value, "8");
        app.modify_bt_dialog_char(3, '2');
        assert_eq!(app.dialog.as_ref().unwrap().up_limit.value, "2");
        // focus=6：trackers（FR-02-39 后 trackers 后移）
        app.modify_bt_dialog_char(6, 'z');
        assert_eq!(
            app.dialog.as_ref().unwrap().trackers.lines[0].value,
            "z",
            "trackers 首行插入"
        );
        // focus=4：空格开代理
        app.dialog = Some(dialog(DialogKind::ModifyBt, 4));
        app.modify_bt_dialog_char(4, ' ');
        assert!(app.dialog.as_ref().unwrap().proxy_open);
        app.shutdown().await;
    }

    #[tokio::test]
    async fn dlg_activate_buttons_route() {
        let mut app = make_app("bt-activate");
        // AddBt：btn=11 取消关闭 / btn=99 无操作
        app.dialog = Some(dialog(DialogKind::AddBt, 0));
        app.dlg_activate_add_bt(11);
        assert!(app.dialog.is_none(), "取消按钮关闭");
        app.dialog = Some(dialog(DialogKind::AddBt, 0));
        app.dlg_activate_add_bt(99);
        assert!(app.dialog.is_some(), "未知按钮无操作");
        app.dialog = Some(dialog(DialogKind::AddBt, 9));
        if let Some(d) = app.dialog.as_mut() {
            d.torrent.set("/nonexistent/ezr-x.torrent");
            d.bt_tree = vec![bt_node("f1", 10, true)];
        }
        app.dlg_activate_add_bt(9);
        assert!(
            app.toast
                .as_deref()
                .is_some_and(|t| t.contains("无法读取种子")),
            "确认按钮走校验链（无效路径 toast）"
        );
        // ModifyBt：btn=8 取消关闭 / btn=7 确定走校验链
        app.dialog = Some(dialog(DialogKind::ModifyBt, 0));
        app.dlg_activate_modify_bt(8);
        assert!(app.dialog.is_none(), "修改对话框取消按钮关闭");
        app.shutdown().await;
    }

    #[tokio::test]
    async fn confirm_add_rejects_corrupt_torrent_file() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-garbage");
        let path = write_multi_torrent(&dir, "ok.torrent");
        let meta = parse_at(&path);
        let garbage = dir.join("garbage.torrent");
        std::fs::write(&garbage, b"not-a-bencoded-torrent").unwrap();
        let mut app = make_app("garbage");
        app.open_add_bt_dialog_with(&path, &meta);
        if let Some(d) = app.dialog.as_mut() {
            d.torrent.set(garbage.to_string_lossy().as_ref());
        }
        app.dlg_confirm_add_bt(false);
        assert!(
            app.toast
                .as_deref()
                .is_some_and(|t| t.contains("无法读取种子文件")),
            "可读但非 bencode 文件 → 解析失败 toast: {:?}",
            app.toast
        );
        assert!(app.dialog.is_some(), "解析失败保持对话框");
        assert!(app.tasks.is_empty(), "解析失败不建任务");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_add_rejects_unsupported_tracker_protocol() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-badtr");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("badtr");
        app.open_add_bt_dialog_with(&path, &meta);
        if let Some(d) = app.dialog.as_mut() {
            d.trackers.set_text("ftp://tracker.example/ann");
        }
        app.dlg_confirm_add_bt(false);
        assert!(
            app.toast
                .as_deref()
                .is_some_and(|t| t.contains("不支持的 tracker 协议")),
            "非法协议 tracker → 拒绝 toast: {:?}",
            app.toast
        );
        assert!(app.dialog.is_some(), "拒绝保持对话框");
        assert!(app.tasks.is_empty(), "拒绝不建任务");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_add_bt_paused_announces_paused_toast() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-paused");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("paused");
        app.dlg_confirm_add_bt(false);
        assert!(app.dialog.is_none(), "无对话框时确认是空操作");
        assert!(app.tasks.is_empty(), "无对话框时确认不建任务");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(true);
        assert_eq!(app.tasks.len(), 1, "暂停添加仍建任务");
        assert_eq!(
            app.tasks[0].state,
            crate::model::TaskState::Paused,
            "BT 暂停添加落暂停态"
        );
        assert!(
            app.toast
                .as_deref()
                .is_some_and(|t| t.contains("已暂停，按空格开始")),
            "BT 暂停 toast: {:?}",
            app.toast
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_add_bt_empty_selection_rejected() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-empty");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("empty");
        app.open_add_bt_dialog_with(&path, &meta);
        if let Some(d) = app.dialog.as_mut() {
            d.bt_tree = vec![bt_node("f1", 10, false)];
        }
        app.dlg_confirm_add_bt(false);
        assert!(
            app.toast
                .as_deref()
                .is_some_and(|t| t.contains("请至少选择一个要下载的文件")),
            "空选守卫 toast: {:?}",
            app.toast
        );
        assert!(app.dialog.is_some(), "空选守卫保持对话框");
        assert!(app.tasks.is_empty(), "空选不建任务");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    fn set_file_selected(d: &mut crate::app::Dialog, file_name: &str, on: bool) {
        fn walk(nodes: &mut [crate::app::bt_tree::BtNode], name: &str, on: bool) -> bool {
            for n in nodes.iter_mut() {
                if !n.is_dir && n.name == name {
                    n.selected = on;
                    return true;
                }
                if n.is_dir && walk(&mut n.children, name, on) {
                    return true;
                }
            }
            false
        }
        assert!(
            walk(&mut d.bt_tree, file_name, on),
            "文件树含目标文件 {file_name}"
        );
    }

    fn prepare_seeding_task(app: &mut App, dir: &std::path::Path, total: u64, done: Vec<u32>) {
        let path = write_multi_torrent(dir, "a.torrent");
        let meta = parse_at(&path);
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        app.selected = 0;
        app.filter = 1;
        let t = &mut app.tasks[0];
        t.state = TaskState::Seeding;
        t.total = total;
        t.downloaded = total;
        t.done_blocks = done.clone();
    }

    #[tokio::test]
    async fn confirm_modify_seeding_new_file_flips_to_downloading() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-seedflip");
        let mut app = make_app("seedflip");
        prepare_seeding_task(&mut app, &dir, 5, vec![0, 1]);
        app.tasks[0].bt.as_mut().unwrap().files[1].selected = false;
        let (spy_tx, mut spy_rx) = tokio::sync::mpsc::channel::<crate::engine::Cmd>(16);
        app.engine = crate::engine::EngineHandle::from_sender(spy_tx);

        app.modify_dialog_entry();
        set_file_selected(app.dialog.as_mut().unwrap(), "b.bin", true);
        app.dlg_confirm_modify_bt();
        assert!(app.dialog.is_none(), "确认后关闭");
        let t = &app.tasks[0];
        assert_eq!(
            t.state,
            TaskState::Downloading,
            "D73①：做种中勾新文件确认即由「做种中」翻「下载中」，不等进度帧"
        );
        assert_eq!(t.total, 12, "total 重算 = 选中文件大小合计");
        assert_eq!(
            t.downloaded, 8,
            "完成度按 piece 记账重算（piece1 跨界整块已含 b 前 3 字节）：< total → 有缺口"
        );
        assert!(
            t.bt.as_ref().unwrap().upload_paused,
            "D73②：做种回退下载态上传暂停标志生效"
        );
        assert!(
            app.toast
                .as_deref()
                .is_some_and(|s| s.starts_with("✓ BT 任务已更新：")),
            "toast 沿既有更新口径（D73⑤），实际: {:?}",
            app.toast
        );
        let got = tokio::time::timeout(std::time::Duration::from_millis(500), spy_rx.recv())
            .await
            .expect("运行态任务确认应发引擎命令")
            .expect("发送端存活");
        match got {
            crate::engine::Cmd::ReconfigureBt { files, .. } => {
                assert!(files[1].selected, "ReconfigureBt 携带勾选后的文件全集");
            }
            other => panic!("应发 ReconfigureBt，实际: {other:?}"),
        }
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_modify_seeding_deselect_completed_stays_seeding() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-seedkeep");
        let mut app = make_app("seedkeep");
        prepare_seeding_task(&mut app, &dir, 12, vec![0, 1, 2]);
        let (spy_tx, mut spy_rx) = tokio::sync::mpsc::channel::<crate::engine::Cmd>(16);
        app.engine = crate::engine::EngineHandle::from_sender(spy_tx);

        app.modify_dialog_entry();
        set_file_selected(app.dialog.as_mut().unwrap(), "b.bin", false);
        app.dlg_confirm_modify_bt();
        assert!(app.dialog.is_none(), "确认后关闭");
        let t = &app.tasks[0];
        assert_eq!(
            t.state,
            TaskState::Seeding,
            "场景 11：取消勾选已完成文件重算仍 100%，保持做种中"
        );
        assert!(
            !t.bt.as_ref().unwrap().upload_paused,
            "上传暂停仅在回退下载态，纯删减不触发"
        );
        assert_eq!(t.total, 5, "total 按剩余选中集合重算");
        assert_eq!(t.downloaded, 5, "已下载按 piece 记账重算");
        let got = tokio::time::timeout(std::time::Duration::from_millis(500), spy_rx.recv())
            .await
            .expect("应发引擎命令")
            .expect("发送端存活");
        match got {
            crate::engine::Cmd::ReconfigureBt { files, .. } => {
                assert!(!files[1].selected, "取消勾选随命令携带（引擎落盘删除）");
            }
            other => panic!("应发 ReconfigureBt，实际: {other:?}"),
        }
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    fn write_shared_piece_torrent(dir: &std::path::Path, file_name: &str) -> String {
        let pieces = [0u8; 20];
        let mut buf = Vec::new();
        buf.extend_from_slice(b"d8:announce14:udp://seed/ann");
        buf.extend_from_slice(b"4:infod5:filesl");
        for (path, len) in [("a.bin", 50u64), ("b.bin", 40u64)] {
            buf.extend_from_slice(format!("d6:lengthi{len}e4:pathl").as_bytes());
            buf.extend_from_slice(format!("{}:{path}", path.len()).as_bytes());
            buf.extend_from_slice(b"ee");
        }
        buf.extend_from_slice(b"e4:name3:tor12:piece lengthi256e6:pieces20:");
        buf.extend_from_slice(&pieces);
        buf.push(b'e');
        buf.push(b'e');
        let path = dir.join(file_name);
        std::fs::write(&path, &buf).unwrap();
        path.to_string_lossy().to_string()
    }

    fn seed_shared_piece_task(app: &mut App, path: &str, meta: &TorrentMeta, save_dir: &str) {
        app.open_add_bt_dialog_with(path, meta);
        app.dlg_confirm_add_bt(false);
        app.selected = 0;
        app.filter = 1;
        let t = &mut app.tasks[0];
        t.save_dir = save_dir.to_string();
        t.bt.as_mut().unwrap().files[1].selected = false;
        t.state = TaskState::Seeding;
        t.total = 50;
        t.downloaded = 50;
        t.done_blocks = vec![0];
        t.bt_file_bytes = vec![50, 0];
    }

    #[tokio::test]
    async fn confirm_modify_restored_seeding_shared_piece_flips_to_downloading() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-seedshard");
        let path = write_shared_piece_torrent(&dir, "s.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("seedshard");
        seed_shared_piece_task(&mut app, &path, &meta, &dir.to_string_lossy());
        std::fs::create_dir_all(dir.join("tor")).unwrap();
        std::fs::write(dir.join("tor/a.bin"), [7u8; 50]).unwrap();
        let (spy_tx, mut spy_rx) = tokio::sync::mpsc::channel::<crate::engine::Cmd>(16);
        app.engine = crate::engine::EngineHandle::from_sender(spy_tx);

        app.modify_dialog_entry();
        set_file_selected(app.dialog.as_mut().unwrap(), "b.bin", true);
        app.dlg_confirm_modify_bt();
        assert!(app.dialog.is_none(), "确认后关闭");
        let t = &app.tasks[0];
        assert_eq!(
            t.state,
            TaskState::Downloading,
            "FR-02-03 v1.16：做种中补选相邻未下载文件确认即翻「下载中」——共享片 \
             done 合成全集不得误判无缺口（重启恢复场景，50B/40B 共享 piece 0）"
        );
        assert_eq!(t.total, 90, "total 重算 = 选中文件大小合计");
        assert_eq!(
            t.downloaded, 50,
            "磁盘感知重算：已落盘 a.bin 保持 50，未落盘 b.bin 计 0"
        );
        assert!(
            t.bt.as_ref().unwrap().upload_paused,
            "D73②：回退下载态上传暂停标志生效"
        );
        let got = tokio::time::timeout(std::time::Duration::from_millis(500), spy_rx.recv())
            .await
            .expect("运行态任务确认应发引擎命令")
            .expect("发送端存活");
        match got {
            crate::engine::Cmd::ReconfigureBt { files, .. } => {
                assert!(files[1].selected, "ReconfigureBt 携带勾选后的文件全集");
            }
            other => panic!("应发 ReconfigureBt，实际: {other:?}"),
        }
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_modify_seeding_with_all_files_on_disk_stays_seeding() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-seedshard2");
        let path = write_shared_piece_torrent(&dir, "s.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("seedshard2");
        seed_shared_piece_task(&mut app, &path, &meta, &dir.to_string_lossy());
        std::fs::create_dir_all(dir.join("tor")).unwrap();
        std::fs::write(dir.join("tor/a.bin"), [7u8; 50]).unwrap();
        std::fs::write(dir.join("tor/b.bin"), [9u8; 40]).unwrap();
        {
            let t = &mut app.tasks[0];
            t.bt.as_mut().unwrap().files[1].selected = true;
            t.total = 90;
            t.downloaded = 90;
            t.bt_file_bytes = vec![50, 40];
        }
        let (spy_tx, mut spy_rx) = tokio::sync::mpsc::channel::<crate::engine::Cmd>(16);
        app.engine = crate::engine::EngineHandle::from_sender(spy_tx);

        app.modify_dialog_entry();
        app.dlg_confirm_modify_bt();
        let t = &app.tasks[0];
        assert_eq!(
            t.state,
            TaskState::Seeding,
            "全部选中文件已落盘（bt_file_bytes 全量）确认后保持做种中——磁盘感知 \
             重算不得把做种任务误打成下载中"
        );
        assert!(
            !t.bt.as_ref().unwrap().upload_paused,
            "未翻转不触发上传暂停"
        );
        assert_eq!(t.downloaded, 90, "downloaded 与磁盘实况一致");
        let more = tokio::time::timeout(std::time::Duration::from_millis(300), spy_rx.recv()).await;
        assert!(
            more.is_ok(),
            "做种中确认仍按运行态发 ReconfigureBt（无缺口也热调其余字段）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_modify_paused_deletes_file_and_keeps_paused() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-pausemod");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("pausemod");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        app.selected = 0;
        std::fs::create_dir_all(dir.join("tor")).unwrap();
        std::fs::write(dir.join("tor/b.bin"), b"1234567").unwrap();
        {
            let t = &mut app.tasks[0];
            t.save_dir = dir.to_string_lossy().into_owned();
            t.state = TaskState::Paused;
            t.total = 12;
            t.downloaded = 8;
            t.done_blocks = vec![0, 1];
        }
        let (spy_tx, mut spy_rx) = tokio::sync::mpsc::channel::<crate::engine::Cmd>(16);
        app.engine = crate::engine::EngineHandle::from_sender(spy_tx);

        app.modify_dialog_entry();
        set_file_selected(app.dialog.as_mut().unwrap(), "b.bin", false);
        app.dlg_confirm_modify_bt();
        assert!(app.dialog.is_none());
        assert!(
            !dir.join("tor/b.bin").exists(),
            "D73⑥：已暂停任务取消勾选在确认时立即删除落盘数据"
        );
        let t = &app.tasks[0];
        assert_eq!(t.state, TaskState::Paused, "已暂停任务不被唤醒");
        assert_eq!(t.total, 5, "total 按新选中集合重算");
        assert_eq!(t.downloaded, 5, "已下载按 piece 记账重算且 ≤ 新 total");
        let more = tokio::time::timeout(std::time::Duration::from_millis(150), spy_rx.recv()).await;
        assert!(
            more.is_err(),
            "非运行态确认不得发引擎命令，实际: {:?}",
            more.ok().flatten()
        );

        app.modify_dialog_entry();
        set_file_selected(app.dialog.as_mut().unwrap(), "b.bin", true);
        app.dlg_confirm_modify_bt();
        assert_eq!(
            app.tasks[0].state,
            TaskState::Paused,
            "D73⑥：勾选新文件不唤醒任务（恢复后补下）"
        );
        assert_eq!(app.tasks[0].total, 12, "total 随重新勾选重算");
        let more = tokio::time::timeout(std::time::Duration::from_millis(150), spy_rx.recv()).await;
        assert!(
            more.is_err(),
            "暂停态勾新文件不得触发引擎启动，实际: {:?}",
            more.ok().flatten()
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_modify_piece_view_follows_selection() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-pcview");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("pcview");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        app.selected = 0;
        {
            let t = &mut app.tasks[0];
            t.state = TaskState::Paused;
            t.save_dir = dir.to_string_lossy().into_owned();
            t.done_blocks = vec![0, 1, 2];
            t.downloaded = 12;
        }
        let (x0, y0, _) = app.tasks[0].chunk_info();
        assert_eq!((x0, y0), (3, 3), "全选基线：3 piece 全完成");
        assert_eq!(app.tasks[0].pieces().len(), 3);

        app.modify_dialog_entry();
        set_file_selected(app.dialog.as_mut().unwrap(), "b.bin", false);
        app.dlg_confirm_modify_bt();
        assert!(app.dialog.is_none(), "确认后关闭");
        let t = &app.tasks[0];
        assert_eq!(t.total, 5, "任务要下载字节 = 剩余选中文件合计");
        let (x1, y1, _) = t.chunk_info();
        assert_eq!(
            (x1, y1),
            (2, 2),
            "取消勾选后分块视图随选中集合收缩：y = 覆盖 piece 数、x = 覆盖集内已完成数（b 独占的 piece 2 退出计数）"
        );
        assert_eq!(
            t.pieces(),
            vec![
                crate::model::PieceState::Done,
                crate::model::PieceState::Done
            ],
            "pieces 网格仅含覆盖 piece，不残留已取消文件的占位格"
        );

        app.modify_dialog_entry();
        set_file_selected(app.dialog.as_mut().unwrap(), "b.bin", true);
        app.dlg_confirm_modify_bt();
        let (x2, y2, _) = app.tasks[0].chunk_info();
        assert_eq!(
            (x2, y2),
            (3, 3),
            "勾回后分块视图随选中集合扩回（已完成 piece 记账保留）"
        );
        assert_eq!(app.tasks[0].total, 12, "要下载字节随勾回恢复");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn make_bt_spec_carries_upload_pause_flag() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-specflag");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        let mut app = make_app("specflag");
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        app.tasks[0].bt.as_mut().unwrap().upload_paused = true;
        let t = app.tasks[0].clone();
        let spec = app.make_bt_spec(&t, &meta, false, false);
        assert!(
            spec.upload_paused,
            "暂停/恢复重启后零上传语义随 spec 存续（D73②）"
        );
        assert!(!spec.seeding);
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    fn seed_bt_task(app: &mut App, tag: &str, dir: &std::path::Path) {
        let path = write_multi_torrent(dir, "a.torrent");
        let meta = parse_at(&path);
        app.open_add_bt_dialog_with(&path, &meta);
        app.dlg_confirm_add_bt(false);
        assert_eq!(app.tasks.len(), 1, "种子任务已建立: {tag}");
    }

    fn map_value(map: &[(String, u64)], path: &str) -> u64 {
        map.iter()
            .find(|(p, _)| p == path)
            .map(|(_, v)| *v)
            .unwrap_or_else(|| panic!("进度表缺 {path}"))
    }

    fn modify_selected(app: &mut App) {
        app.selected = 0;
        app.modify_dialog_entry();
    }

    fn modify_selected_with_progress(app: &mut App, downloaded: u64, done_blocks: &[u32]) {
        app.tasks[0].downloaded = downloaded;
        app.tasks[0].done_blocks = done_blocks.to_vec();
        modify_selected(app);
    }

    fn seeded_modify_selected(
        app: &mut App,
        tag: &str,
        downloaded: u64,
        done_blocks: &[u32],
    ) -> std::path::PathBuf {
        let dir = crate::model::testenv::uniq_tmp_dir(&format!("ezr-btdlg-{tag}"));
        seed_bt_task(app, tag, &dir);
        modify_selected_with_progress(app, downloaded, done_blocks);
        dir
    }

    fn open_add_dialog_only_b_selected(app: &mut App, tag: &str) -> std::path::PathBuf {
        let dir = crate::model::testenv::uniq_tmp_dir(&format!("ezr-btdlg-{tag}"));
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        app.open_add_bt_dialog_with(&path, &meta);
        let d = app.dialog.as_mut().unwrap();
        d.bt_toggle_expand_at_cursor();
        let b_row = d
            .bt_rows()
            .iter()
            .position(|(_, n)| !n.is_dir && n.path == "tor/b.bin")
            .unwrap();
        d.bt_list_move(b_row as i32);
        d.bt_toggle_cursor();
        app.dlg_confirm_add_bt(false);
        dir
    }

    fn dialog_edit_toggle_sub_a(app: &mut App) {
        let d = app.dialog.as_mut().unwrap();
        d.bt_toggle_expand_at_cursor();
        let sub_row = d
            .bt_rows()
            .iter()
            .position(|(_, n)| n.is_dir && n.path == "tor/sub")
            .unwrap();
        d.bt_list_move(sub_row as i32);
        d.bt_toggle_expand_at_cursor();
        let a_row = d
            .bt_rows()
            .iter()
            .position(|(_, n)| !n.is_dir && n.path == "tor/sub/a.txt")
            .unwrap();
        d.bt_list_move(a_row as i32);
        d.bt_toggle_cursor();
    }

    #[tokio::test]
    async fn bt_progress_map_follows_done_piece_distribution() {
        // 列值不按文件序灌满，按真实
        // done piece 与文件字节范围的几何交集分摊——与分块窗口 🟩 分布同源。
        // 布局：a.txt [0,5)（piece 0/1）、b.bin [5,12)（piece 1/2），piece=4。
        // done = {0, 2}（乱序：b.bin 尾 piece 先完成）→ a=4/5=80%、b=4/7=57.1%；
        // 顺序灌满旧算法会得 a=5（100%）、b=0——本断言即该 bug 的回归判别式。
        let mut app = make_app("pmap");
        let dir = seeded_modify_selected(&mut app, "pmap", 8, &[2, 0]);
        let d = app.dialog.as_ref().unwrap();
        let map = d.bt_progress_map(&app.tasks);
        assert_eq!(
            map_value(&map, "tor/sub/a.txt"),
            4,
            "首文件 = done piece 交集 4/5（非灌满 100%）"
        );
        assert_eq!(
            map_value(&map, "tor/b.bin"),
            4,
            "后置文件先有字节 4/7（乱序分布，非顺序补零）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bt_progress_map_counts_partial_piece_bytes_for_single_selected_file() {
        let mut app = make_app("pmap-partial");
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-pmap-partial");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        app.open_add_bt_dialog_with(&path, &meta);
        {
            let d = app.dialog.as_mut().unwrap();
            d.bt_toggle_expand_at_cursor();
            let sub_row = d
                .bt_rows()
                .iter()
                .position(|(_, n)| n.is_dir && n.path == "tor/sub")
                .unwrap();
            d.bt_list_move(sub_row as i32 - d.bt_cursor as i32);
            d.bt_toggle_expand_at_cursor();
            let a_row = d
                .bt_rows()
                .iter()
                .position(|(_, n)| !n.is_dir && n.path == "tor/sub/a.txt")
                .unwrap();
            d.bt_list_move(a_row as i32 - d.bt_cursor as i32);
            d.bt_toggle_cursor();
        }
        app.dlg_confirm_add_bt(false);
        assert_eq!(app.tasks.len(), 1);
        let files = app.tasks[0].bt.as_ref().unwrap().files.clone();
        assert_eq!(
            files.iter().map(|f| f.selected).collect::<Vec<_>>(),
            vec![false, true],
            "仅 b.bin 勾选（磁力单勾选同构场景）"
        );
        app.tasks[0].state = crate::model::TaskState::Downloading;
        app.tasks[0].downloaded = 2;
        app.tasks[0].done_blocks = Vec::new();
        app.tasks[0].partial_blocks = vec![2];
        app.tasks[0].bt_file_bytes = vec![0, 2];
        app.selected = 0;
        app.modify_dialog_entry();
        let d = app.dialog.as_ref().unwrap();
        let map = d.bt_progress_map(&app.tasks);
        assert_eq!(
            map_value(&map, "tor/b.bin"),
            2,
            "部分片到手字节计入文件进度（十五轮 bug 复现判据：done=∅ 不得显示 0）"
        );
        assert_eq!(map_value(&map, "tor/sub/a.txt"), 0, "未选文件恒 0");
        assert_eq!(
            map.iter().map(|(_, v)| *v).sum::<u64>(),
            app.tasks[0].downloaded,
            "Σ 文件值 = 任务 downloaded（与列表进度条同源守恒）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bt_progress_map_falls_back_to_geometry_on_length_mismatch() {
        let mut app = make_app("pmap-mismatch");
        let dir = seeded_modify_selected(&mut app, "pmap-mismatch", 4, &[0]);
        app.tasks[0].bt_file_bytes = vec![99];
        let d = app.dialog.as_ref().unwrap();
        let map = d.bt_progress_map(&app.tasks);
        assert_eq!(
            map_value(&map, "tor/sub/a.txt"),
            4,
            "file_bytes 长度与快照不符 → 回退 done 几何交集"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bt_progress_map_boundary_piece_splits_and_sum_matches_downloaded() {
        // 跨文件边界 piece（piece 1 = [4,8)：a.txt 1 字节 + b.bin 3 字节）按几何
        // 交集在两文件间拆分；Σ 文件值 = 任务 downloaded（与引擎
        // recompute_downloaded = Σ done piece 落盘字节同源对账）。
        let mut app = make_app("pmapedge");
        let dir = seeded_modify_selected(&mut app, "pmapedge", 4, &[1]);
        let d = app.dialog.as_ref().unwrap();
        let map = d.bt_progress_map(&app.tasks);
        assert_eq!(
            map_value(&map, "tor/sub/a.txt"),
            1,
            "piece 1 在 a.txt 的 1 字节"
        );
        assert_eq!(
            map_value(&map, "tor/b.bin"),
            3,
            "piece 1 在 b.bin 的 3 字节"
        );
        let total: u64 = map.iter().map(|(_, v)| *v).sum();
        assert_eq!(total, 4, "Σ 文件值 = downloaded（对账口径）");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bt_progress_map_completed_all_full() {
        // done = 全覆盖 {0,1,2} → 选中文件全部灌满 100%（完成态全 🟩 同构）。
        let mut app = make_app("pmapfull");
        let dir = seeded_modify_selected(&mut app, "pmapfull", 12, &[0, 1, 2]);
        let d = app.dialog.as_ref().unwrap();
        let map = d.bt_progress_map(&app.tasks);
        assert_eq!(map_value(&map, "tor/sub/a.txt"), 5);
        assert_eq!(map_value(&map, "tor/b.bin"), 7);
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bt_progress_map_unselected_zero_and_no_overflow() {
        // D109④：未选文件恒 0（FR-02-19 未选不落盘）——piece 1 与未选 b.bin
        // 几何相交 3 字节，但引擎只写选中文件，b.bin 恒 0、不溢出。
        let mut app = make_app("pmap2");
        let dir = open_add_dialog_only_b_selected(&mut app, "pmap2");
        modify_selected_with_progress(&mut app, 5, &[0, 1]);
        let d = app.dialog.as_ref().unwrap();
        let map = d.bt_progress_map(&app.tasks);
        assert_eq!(
            map_value(&map, "tor/sub/a.txt"),
            5,
            "选中首文件灌满（done∩文件 = 全 size）"
        );
        assert_eq!(
            map_value(&map, "tor/b.bin"),
            0,
            "未选文件恒 0（几何相交不落盘）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bt_progress_map_uses_open_time_snapshot_not_edit_state() {
        // D109②：列值 = 磁盘态——对话框内勾选/取消勾选为待确认编辑态，不改变该列
        // （确认后才按新勾选集落盘生效）。
        let mut app = make_app("pmap3");
        let dir = seeded_modify_selected(&mut app, "pmap3", 8, &[0, 2]);
        let before = {
            let d = app.dialog.as_ref().unwrap();
            d.bt_progress_map(&app.tasks)
        };
        dialog_edit_toggle_sub_a(&mut app);
        let after = {
            let d = app.dialog.as_ref().unwrap();
            d.bt_progress_map(&app.tasks)
        };
        assert_eq!(before, after, "对话框内勾选编辑不影响列值（磁盘态）");
        assert_eq!(map_value(&after, "tor/sub/a.txt"), 4);
        assert_eq!(map_value(&after, "tor/b.bin"), 4);
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bt_progress_map_empty_without_snapshot_or_task() {
        // D109①：添加对话框无任务进度语义（bt_prog_files 恒空）→ 空表；
        // task_id 缺失 → 空表。
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-pmap4");
        let mut app = make_app("pmap4");
        seed_bt_task(&mut app, "pmap4", &dir);
        let d = crate::app::Dialog::blank();
        assert!(d.bt_progress_map(&app.tasks).is_empty(), "无快照 → 空表");
        let path = write_multi_torrent(&dir, "a.torrent");
        let meta = parse_at(&path);
        app.open_add_bt_dialog_with(&path, &meta);
        let d = app.dialog.as_ref().unwrap();
        assert!(
            d.bt_progress_map(&app.tasks).is_empty(),
            "添加对话框（无 task_id）→ 空表"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bt_dir_selected_size_excludes_unselected_files() {
        // D109⑤（qBittorrent
        // recalculateProgress 口径）：目录行分母 = 子树**选中**文件 size 合计——
        // 未选文件剔出分母（Ignored 子项 continue），否则选中文件全满目录仍
        // 到不了 100%（未选 size 稀释：tor = 5/12 = 41.7% 的旧口径退役）。
        let mut app = make_app("dirsel");
        let dir = open_add_dialog_only_b_selected(&mut app, "dirsel");
        modify_selected(&mut app);
        let d = app.dialog.as_ref().unwrap();
        assert_eq!(
            d.bt_dir_selected_size("tor"),
            5,
            "目录分母 = 选中 a.txt 5（未选 b.bin 7 剔出）"
        );
        assert_eq!(
            d.bt_dir_selected_size("tor/sub"),
            5,
            "子目录分母 = 选中子树合计"
        );
        assert_eq!(
            d.bt_dir_selected_size("tor/b.bin"),
            0,
            "文件路径非目录前缀 → 0"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bt_dir_selected_size_uses_open_time_snapshot() {
        // 分母基准 = 打开时快照勾选态（磁盘态，D109② 同源）：对话框内勾选编辑
        // 不改目录分母（确认后才按新勾选集落盘生效）。
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-btdlg-dirsnap");
        let mut app = make_app("dirsnap");
        seed_bt_task(&mut app, "dirsnap", &dir);
        modify_selected(&mut app);
        let before = app.dialog.as_ref().unwrap().bt_dir_selected_size("tor");
        dialog_edit_toggle_sub_a(&mut app);
        let after = app.dialog.as_ref().unwrap().bt_dir_selected_size("tor");
        assert_eq!(before, 12, "打开时快照 = 全选 12");
        assert_eq!(after, before, "编辑态取消勾选不改目录分母（磁盘态）");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bt_dir_selected_size_all_unselected_zero_denominator() {
        // qBittorrent recalculateProgress：子树无选中项（tSize == 0）→ 目录
        // progress = 1.0——app 层提供分母 0，渲染层空分母臂转 100%（无可下载
        // 内容的目录 = 完整）；文件行未选恒 0 口径（D109④）不变。
        let mut d = crate::app::Dialog::blank();
        d.bt_prog_files = vec![
            BtFile {
                path: "tor/a.txt".to_string(),
                size: 5,
                selected: false,
            },
            BtFile {
                path: "tor/b.bin".to_string(),
                size: 7,
                selected: false,
            },
        ];
        assert_eq!(
            d.bt_dir_selected_size("tor"),
            0,
            "全未选 → 分母 0（渲染层 100% 臂）"
        );
    }
}
