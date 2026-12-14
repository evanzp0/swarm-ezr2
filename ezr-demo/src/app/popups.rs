use super::*;

impl App {
    pub fn open_pieces(&mut self) {
        let Some(t) = self.sel_task() else {
            self.set_toast("未选中任务，无法查看分块");
            return;
        };
        if !t.supports_pieces() {
            self.set_toast("该任务不支持分块下载（服务器不支持断点续传），无 pieces 信息");
            return;
        }
        if t.total == 0 {
            self.set_toast("任务内容为空，无分块信息");
            return;
        }
        self.pieces_open = true;
        self.pieces_follow = true;
        self.pieces_scroll = 0;
        self.pieces_pos = None;
        self.pieces_drag = None;
    }

    pub fn close_pieces(&mut self) {
        self.pieces_open = false;
        self.pieces_area = None;
        self.pieces_pos = None;
        self.pieces_drag = None;
    }

    pub(super) fn pieces_scroll_by(&mut self, delta: i32) {
        if delta < 0 {
            self.pieces_scroll = self
                .pieces_scroll
                .saturating_sub(delta.unsigned_abs() as usize);
        } else {
            self.pieces_scroll = self.pieces_scroll.saturating_add(delta as usize);
        }
    }

    pub(super) fn trackers_scroll_by(&mut self, delta: i32) {
        if delta < 0 {
            self.trackers_scroll = self
                .trackers_scroll
                .saturating_sub(delta.unsigned_abs() as usize);
        } else {
            self.trackers_scroll = self.trackers_scroll.saturating_add(delta as usize);
        }
    }

    pub(crate) fn magnet_dup(&self, btih: &str, magnet: &str) -> bool {
        (self.meta_open && self.meta_btih == btih)
            || self
                .tasks
                .iter()
                .any(|t| t.url == magnet || magnet_task_btih(&t.url).is_some_and(|b| b == btih))
    }

    pub(crate) fn start_meta_session(&mut self, info: MagnetInfo) {
        if self.magnet_dup(&info.btih, &info.magnet) {
            self.open_error_window("该链接的任务已存在");
            return;
        }
        self.meta_open = true;
        self.meta_magnet = info.magnet;
        self.meta_btih = info.btih;
        self.meta_trackers = info.trackers;
        self.meta_start = Instant::now();
        self.meta_pos = None;
        self.meta_drag = None;
        self.meta_area = None;
        self.meta_btn_rect = None;
    }

    pub(crate) fn close_meta_window(&mut self) {
        self.meta_open = false;
        self.meta_magnet = String::new();
        self.meta_btih = String::new();
        self.meta_trackers = Vec::new();
        self.meta_pos = None;
        self.meta_drag = None;
        self.meta_area = None;
        self.meta_btn_rect = None;
    }

    pub(crate) fn meta_ready_transition(&mut self) {
        let magnet = std::mem::take(&mut self.meta_magnet);
        let trackers = std::mem::take(&mut self.meta_trackers);
        let btih = std::mem::take(&mut self.meta_btih);
        self.meta_open = false;
        self.meta_pos = None;
        self.meta_drag = None;
        self.meta_area = None;
        self.meta_btn_rect = None;
        self.open_add_bt_dialog_from_magnet(&magnet, &btih, &trackers);
    }

    pub fn open_trackers_popup(&mut self) {
        let Some(t) = self.sel_task() else {
            self.set_toast("未选中任务，无法查看 trackers");
            return;
        };
        if !t.protocol.is_bt() {
            self.set_toast("该任务没有 trackers（仅 BT 任务支持）");
            return;
        }
        self.trackers_open = true;
        self.trackers_pos = None;
        self.trackers_drag = None;
        self.trackers_area = None;
        self.trackers_scroll = 0;
    }

    pub fn close_trackers_popup(&mut self) {
        self.trackers_open = false;
        self.trackers_area = None;
        self.trackers_pos = None;
        self.trackers_drag = None;
    }

    pub fn open_val_popup(&mut self, field: DetailField) {
        let Some(t) = self.sel_task() else {
            return;
        };
        let text = match field {
            DetailField::Checksum => {
                let Some(ck) = &t.checksum else { return };
                ck.value.clone()
            }
            DetailField::Url => t.url.clone(),
            DetailField::Failed => t.error.clone().unwrap_or_else(|| "未知错误".to_string()),
            DetailField::SavePath => t.save_path.clone(),
        };
        self.val_open = true;
        self.val_field = field;
        self.val_title = field.title().to_string();
        self.val_text = text;
        self.val_scroll = 0;
        self.val_pos = None;
        self.val_drag = None;
    }

    pub fn close_val_popup(&mut self) {
        self.val_open = false;
        self.val_area = None;
        self.val_pos = None;
        self.val_drag = None;
        self.val_sb = None;
    }

    pub(super) fn val_scroll_by(&mut self, delta: i32) {
        if delta < 0 {
            self.val_scroll = self
                .val_scroll
                .saturating_sub(delta.unsigned_abs() as usize);
        } else {
            self.val_scroll = self.val_scroll.saturating_add(delta as usize);
        }
    }
}
