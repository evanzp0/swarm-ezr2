use super::magnet::magnet_same_target;
use super::tree::{bt_disk_selected_bytes, files_in_metainfo_order, new_total_of};
use crate::app::dialog_keys::CAP_TEXT;
use crate::app::meta::MagnetDialogState;
use crate::app::{App, Dialog, DialogKind};
use crate::bt::metainfo::TorrentMeta;
use crate::engine::Cmd;
use crate::model::{BtFile, BtTaskData, Protocol, Task, TaskState};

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

    pub(crate) fn add_bt_dialog_enter(&mut self, focus: usize) {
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

    pub(crate) fn modify_bt_dialog_enter(&mut self, focus: usize) {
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

    pub(crate) fn add_bt_dialog_char(&mut self, focus: usize, c: char) {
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
                crate::app::dialog_keys::insert_conns_digit(d, c);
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

    pub(crate) fn modify_bt_dialog_char(&mut self, focus: usize, c: char) {
        match focus {
            0 => self.bt_list_char(c),
            1 => {
                let d = self.dialog.as_mut().unwrap();
                crate::app::dialog_keys::insert_conns_digit(d, c);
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
            crate::app::dialog_keys::insert_limit(&mut d.down_limit, c);
        } else {
            crate::app::dialog_keys::insert_limit(&mut d.up_limit, c);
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

    pub(crate) fn dlg_activate_add_bt(&mut self, btn: usize) {
        match btn {
            9 => self.dlg_confirm_add_bt(false),
            10 => self.dlg_confirm_add_bt(true),
            11 => self.dialog = None,
            _ => {}
        }
    }

    pub(crate) fn dlg_activate_modify_bt(&mut self, btn: usize) {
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
        let max_down = crate::app::dialogs::parse_speed_limit(&down_raw).unwrap_or(down_prefill);
        let max_up = crate::app::dialogs::parse_speed_limit(&up_raw).unwrap_or(up_prefill);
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

    pub(crate) fn parse_limit_field(
        &mut self,
        raw: &str,
        fallback: u64,
        focus: usize,
    ) -> Option<u64> {
        if raw.is_empty() {
            return Some(fallback);
        }
        match crate::app::dialogs::parse_speed_limit(raw) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::testutil;
    use crate::model::{Protocol, ProxyChoice, Task};

    const HEX_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn bt_fixture(tag: &str) -> (App, std::path::PathBuf, TorrentMeta) {
        let dir = crate::model::testenv::uniq_tmp_dir(tag);
        let path = crate::tests::support::write_announce_list_torrent(
            &dir,
            "a.torrent",
            Some(crate::tests::support::TORRENT_FILES),
        );
        let meta = TorrentMeta::parse(&std::fs::read(&path).unwrap()).unwrap();
        let mut app = testutil::make_app_in("ezr-cf", tag);
        app.open_add_bt_dialog_with(&path, &meta);
        (app, dir, meta)
    }

    fn modify_fixture(tag: &str) -> App {
        let (mut app, dir, _meta) = bt_fixture(tag);
        app.dlg_confirm_add_bt(false);
        app.selected = 0;
        app.modify_dialog_entry();
        assert_eq!(app.dialog.as_ref().unwrap().kind, DialogKind::ModifyBt);
        std::fs::remove_dir_all(&dir).ok();
        app
    }

    #[tokio::test]
    async fn bt_list_char_deselect_hard() {
        let (mut app, dir, _meta) = bt_fixture("ezr-cf-n");
        app.add_bt_dialog_char(2, 'n');
        assert_eq!(app.dialog.as_ref().unwrap().bt_counts().0, 0, "n 全不选");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn bt_trackers_newline_hard() {
        let (mut app, dir, _meta) = bt_fixture("ezr-cf-nl");
        app.toast = None;
        app.bt_trackers_newline();
        assert!(app.toast.is_none(), "换行成功不报行数上限");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn add_char_dir_and_control_hard() {
        let (mut app, dir, _meta) = bt_fixture("ezr-cf-dir");
        let base = app.dialog.as_ref().unwrap().dir.value.clone();
        app.add_bt_dialog_char(1, 'x');
        assert!(
            app.dialog.as_ref().unwrap().dir.value.ends_with('x'),
            "普通字符入 dir"
        );
        app.add_bt_dialog_char(1, '\u{1}');
        assert_eq!(
            app.dialog.as_ref().unwrap().dir.value,
            format!("{base}x"),
            "控制字符被拒"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn add_char_proxy_guard_hard() {
        let (mut app, dir, _meta) = bt_fixture("ezr-cf-px");
        app.add_bt_dialog_char(6, 'x');
        assert!(
            !app.dialog.as_ref().unwrap().proxy_open,
            "非空格不开代理下拉"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn add_char_space_fallback_hard() {
        let (mut app, dir, meta) = bt_fixture("ezr-cf-sp");
        let path = crate::tests::support::write_announce_list_torrent(
            &dir,
            "a.torrent",
            Some(crate::tests::support::TORRENT_FILES),
        );
        app.add_bt_dialog_char(11, ' ');
        assert!(app.dialog.is_none(), "空格在取消钮臂 = 关框");
        app.open_add_bt_dialog_with(&path, &meta);
        app.add_bt_dialog_char(11, 'x');
        assert!(app.dialog.is_some(), "非空格不触发钮臂");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn modify_char_space_fallback_hard() {
        let mut app = modify_fixture("ezr-cf-msp");
        app.modify_bt_dialog_char(8, ' ');
        assert!(app.dialog.is_none(), "空格在修改取消钮臂 = 关框");
        app.dlg_confirm_add_bt(false);
        app.selected = 0;
        app.modify_dialog_entry();
        app.modify_bt_dialog_char(8, 'x');
        assert!(app.dialog.is_some(), "非空格不触发钮臂");
        app.modify_bt_dialog_char(4, 'x');
        assert!(
            !app.dialog.as_ref().unwrap().proxy_open,
            "非空格不开代理下拉"
        );
        app.shutdown().await;
    }

    #[tokio::test]
    async fn activate_add_btn10_hard() {
        let (mut app, dir, _meta) = bt_fixture("ezr-cf-a10");
        app.dlg_activate_add_bt(10);
        assert_eq!(app.tasks.len(), 1, "仅添加钮建暂停任务");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn activate_modify_btn7_hard() {
        let mut app = modify_fixture("ezr-cf-m7");
        app.dlg_activate_modify_bt(7);
        assert!(app.dialog.is_none(), "确定钮应用并关框");
        app.shutdown().await;
    }

    #[test]
    fn merge_push_and_scheme_hard() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-cf-mrg");
        let path = crate::tests::support::write_announce_list_torrent(
            &dir,
            "a.torrent",
            Some(crate::tests::support::TORRENT_FILES),
        );
        let meta = TorrentMeta::parse(&std::fs::read(&path).unwrap()).unwrap();
        let (_out, ignored) =
            App::merge_trackers(&["ftp://x".into(), "ftp://x".into()], &meta, &[]);
        assert_eq!(ignored.len(), 1, "ignored 去重");
        let (out2, _ig2) = App::merge_trackers(
            &["http://t/1".into(), "ws://t/2".into(), "wss://t/3".into()],
            &meta,
            &[],
        );
        assert!(out2.iter().any(|u| u == "http://t/1"), "http scheme 允许");
        assert!(out2.iter().any(|u| u == "ws://t/2"), "ws scheme 允许");
        assert!(out2.iter().any(|u| u == "wss://t/3"), "wss scheme 允许");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn unique_task_name_hard() {
        let mut app = testutil::make_app_in("ezr-cf-unq", "u");
        let mk = |id: u32, name: &str| {
            Task::new_queued(
                id,
                name.into(),
                Protocol::Http,
                format!("http://x/{id}"),
                "/d".into(),
                8,
                3,
                None,
                ProxyChoice::Direct,
                0,
            )
        };
        app.tasks = vec![mk(1, "n"), mk(2, "n.1")];
        assert_eq!(app.unique_task_name("n", "/d"), "n.2", "序列推进");
        app.shutdown().await;
    }

    #[tokio::test]
    async fn confirm_proxy_clamp_hard() {
        let (mut app, dir, _meta) = bt_fixture("ezr-cf-pc");
        app.dialog.as_mut().unwrap().proxy_sel = 2;
        app.proxy_options = vec![ProxyChoice::Direct, ProxyChoice::Named("p1".into())];
        app.dlg_confirm_add_bt(false);
        assert_eq!(
            app.tasks[0].proxy,
            ProxyChoice::Named("p1".into()),
            "越界 proxy_sel 钳制到末位"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn dup_btih_reject_hard() {
        let (mut app, dir, meta) = bt_fixture("ezr-cf-dup");
        let mk_ms = || crate::app::meta::MagnetDialogState {
            link: libtorrent::magnet::MagnetLink {
                btih: [0xaa; 20],
                btih_hex: HEX_A.to_string(),
                btv2: None,
                raw: format!("magnet:?xt=urn:btih:{HEX_A}"),
                dn: None,
                tr: vec![],
            },
            info_bytes: meta.info_bytes.clone(),
            seed_peers: Vec::new(),
        };
        let raw1 = format!("magnet:?xt=urn:btih:{HEX_A}");
        app.dialog.as_mut().unwrap().torrent = crate::textfield::TextInput::with_value(&raw1);
        app.dialog.as_mut().unwrap().bt_magnet = Some(mk_ms());
        app.dlg_confirm_add_bt(false);
        assert_eq!(app.tasks.len(), 1, "首次磁力建任务");
        let path = crate::tests::support::write_announce_list_torrent(
            &dir,
            "a.torrent",
            Some(crate::tests::support::TORRENT_FILES),
        );
        app.open_add_bt_dialog_with(&path, &meta);
        let raw2 = format!("magnet:?xt=urn:btih:{HEX_A}&dn=other");
        app.dialog.as_mut().unwrap().torrent = crate::textfield::TextInput::with_value(&raw2);
        app.dialog.as_mut().unwrap().bt_magnet = Some(mk_ms());
        app.dlg_confirm_add_bt(false);
        assert_eq!(app.tasks.len(), 1, "同 btih 拒绝二次建任务");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }
}
