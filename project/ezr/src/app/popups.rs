use super::App;

impl App {
    pub(crate) fn trackers_scroll_by(&mut self, delta: i32) {
        if delta < 0 {
            self.trackers_scroll = self
                .trackers_scroll
                .saturating_sub(delta.unsigned_abs() as usize);
        } else {
            self.trackers_scroll = self.trackers_scroll.saturating_add(delta as usize);
        }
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
}

#[cfg(test)]
mod popups_hard {
    use ratatui::layout::Rect;

    use super::super::testutil::{dl_task, make_app_in};
    use super::App;
    use crate::model::{Protocol, Task};

    fn app(tag: &str) -> App {
        make_app_in("ezr-pophard", tag)
    }

    fn bt_task(id: u32) -> Task {
        let mut t = dl_task(id, "bt.bin");
        t.protocol = Protocol::Bt;
        t
    }

    fn seeded(tag: &str, t: Task) -> App {
        let mut a = app(tag);
        a.tasks.push(t);
        a.selected = 0;
        a
    }

    #[tokio::test]
    async fn trackers_scroll_moves_both_directions() {
        let mut a = app("scroll");
        a.trackers_scroll = 5;
        a.trackers_scroll_by(-3);
        assert_eq!(a.trackers_scroll, 2, "负 delta 走饱和下卷");
        a.trackers_scroll_by(3);
        assert_eq!(a.trackers_scroll, 5, "正 delta 走饱和上卷");
        a.trackers_scroll_by(0);
        assert_eq!(a.trackers_scroll, 5, "零 delta 无位移");
        a.shutdown().await;
    }

    #[tokio::test]
    async fn open_trackers_rejects_http_with_toast() {
        let mut a = seeded("http", dl_task(1, "f.bin"));
        a.open_trackers_popup();
        assert!(!a.trackers_open, "非 BT 任务不弹窗");
        assert!(
            a.toast
                .as_deref()
                .is_some_and(|m| m.contains("该任务没有 trackers")),
            "非 BT 门控 toast: {:?}",
            a.toast
        );
        a.shutdown().await;
    }

    #[tokio::test]
    async fn open_trackers_admits_bt_task() {
        let mut a = seeded("bt", bt_task(1));
        a.open_trackers_popup();
        assert!(a.trackers_open, "BT 任务弹窗");
        assert_eq!(a.trackers_scroll, 0, "打开时滚动复位");
        assert!(
            a.trackers_area.is_none() && a.trackers_pos.is_none(),
            "打开时几何态清空"
        );
        a.shutdown().await;
    }

    #[tokio::test]
    async fn close_trackers_clears_popup_state() {
        let mut a = seeded("close", bt_task(1));
        a.open_trackers_popup();
        a.trackers_area = Some(Rect {
            x: 0,
            y: 0,
            width: 10,
            height: 5,
        });
        a.close_trackers_popup();
        assert!(!a.trackers_open, "关闭后弹窗标志清除");
        assert!(
            a.trackers_area.is_none() && a.trackers_pos.is_none() && a.trackers_drag.is_none(),
            "关闭后几何态全清"
        );
        a.shutdown().await;
    }
}
