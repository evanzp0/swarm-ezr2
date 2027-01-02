use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

use super::testutil::{dialog, make_app_in};
use super::{App, DialogKind, Panel, SbKey};
use crate::model::checksum::CK_NONE;
use crate::scrollbar::{Bar, Hit};

fn mev(kind: MouseEventKind, col: u16, row: u16) -> MouseEvent {
    MouseEvent {
        kind,
        column: col,
        row,
        modifiers: KeyModifiers::NONE,
    }
}

fn app(tag: &str) -> App {
    make_app_in("ezr-mousehard", tag)
}

fn rect(x: u16, y: u16, w: u16, h: u16) -> Rect {
    Rect {
        x,
        y,
        width: w,
        height: h,
    }
}

fn bt_dialog(kind: DialogKind) -> super::Dialog {
    let mut d = dialog(kind, 0);
    d.trackers.set_text("udp://a/ann\nudp://b/ann");
    d.cookies.set_text("k=v\nj=1");
    d
}

fn seed_bt_tree(d: &mut super::Dialog) {
    d.bt_tree = super::bt_tree::bt_build_tree(&[
        crate::model::BtFile {
            path: "root/a.bin".into(),
            size: 10,
            selected: true,
        },
        crate::model::BtFile {
            path: "root/sub/b.bin".into(),
            size: 20,
            selected: true,
        },
    ]);
}

fn btbtn_dialog_app(tag: &str) -> App {
    let mut a = app(tag);
    a.dialog = Some(bt_dialog(DialogKind::AddBt));
    seed_bt_tree(a.dialog.as_mut().unwrap());
    a.dlg_btbtn_rects = vec![(rect(2, 10, 8, 1), 0), (rect(12, 10, 8, 1), 1)];
    a
}

fn btfile_row_app(tag: &str) -> App {
    let mut a = app(tag);
    a.dialog = Some(bt_dialog(DialogKind::AddBt));
    seed_bt_tree(a.dialog.as_mut().unwrap());
    a.dlg_btfile_rects = vec![(rect(2, 6, 30, 1), 0)];
    a
}

#[tokio::test]
async fn hard_dialog_btbtn_all_and_none_toggle_every_row() {
    let mut a = btbtn_dialog_app("btbtn");
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 4, 10));
    let d = a.dialog.as_ref().unwrap();
    assert_eq!(d.bt_counts().0, 2, "全选按钮必须选中全部文件");
    assert_eq!(d.focus, 2, "AddBt 文件列表焦点 = 2");

    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 14, 10));
    assert_eq!(
        a.dialog.as_ref().unwrap().bt_counts().0,
        0,
        "全不选按钮必须清空全部文件选择"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_btbtn_modify_bt_focus_is_zero() {
    let mut a = app("btbtn2");
    a.dialog = Some(bt_dialog(DialogKind::ModifyBt));
    a.dlg_btbtn_rects = vec![(rect(2, 10, 8, 1), 1)];
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 4, 10));
    assert_eq!(
        a.dialog.as_ref().unwrap().focus,
        0,
        "ModifyBt 文件列表焦点 = 0"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_btfile_dir_click_expands_and_sets_cursor() {
    let mut a = btfile_row_app("btfile-dir");
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 20, 6));
    let d = a.dialog.as_ref().unwrap();
    assert_eq!(d.bt_cursor, 0, "目录行点击置 bt_cursor");
    assert!(d.bt_follow, "目录行点击开启 follow");
    assert!(d.bt_tree[0].expanded, "目录行点击展开目录");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_btfile_checkbox_click_toggles_selection() {
    let mut a = btfile_row_app("btfile-cb");
    let before = a.dialog.as_ref().unwrap().bt_counts().0;
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 4, 6));
    let after = a.dialog.as_ref().unwrap().bt_counts().0;
    assert_ne!(before, after, "复选框列点击必须翻转选择");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_btfile_file_row_click_toggles() {
    let mut a = app("btfile-file");
    a.dialog = Some(bt_dialog(DialogKind::AddBt));
    seed_bt_tree(a.dialog.as_mut().unwrap());
    a.dialog.as_mut().unwrap().bt_tree[0].expanded = true;
    let idx = a
        .dialog
        .as_ref()
        .unwrap()
        .bt_rows()
        .iter()
        .position(|(_, n)| !n.is_dir)
        .expect("必须有文件行");
    a.dlg_btfile_rects = vec![(rect(2, 6, 30, 1), idx)];
    let before = a.dialog.as_ref().unwrap().bt_counts().0;
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 20, 6));
    assert_ne!(
        a.dialog.as_ref().unwrap().bt_counts().0,
        before,
        "文件行点击必须翻转选择"
    );
    assert_eq!(a.dialog.as_ref().unwrap().bt_cursor, idx);
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_ck_none_clears_checksum_value() {
    let mut a = app("ck-none");
    a.dialog = Some(dialog(DialogKind::Add, 4));
    a.dialog.as_mut().unwrap().ck_value.set("abc");
    a.dialog.as_mut().unwrap().ck_open = true;
    a.dlg_ck_rects = vec![(rect(2, 6, 30, 1), CK_NONE)];
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 6));
    let d = a.dialog.as_ref().unwrap();
    assert_eq!(d.ck_type, CK_NONE, "点选无校验项");
    assert_eq!(d.ck_sel, CK_NONE);
    assert!(!d.ck_open, "选择后收起");
    assert!(d.ck_value.value.is_empty(), "无校验必须清空校验码");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_ck_click_outside_closes_only_popup() {
    let mut a = app("ck-out");
    a.dialog = Some(dialog(DialogKind::Add, 4));
    a.dialog.as_mut().unwrap().ck_open = true;
    a.dlg_ck_rects = vec![(rect(2, 6, 30, 1), 1)];
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 20));
    let d = a.dialog.as_ref().unwrap();
    assert!(!d.ck_open, "点外收起下拉");
    assert_eq!(d.ck_type, 4, "点外不改选择");
    assert!(a.dialog.is_some(), "点外不关对话框");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_ck_open_close_rect_only_closes_popup() {
    let mut a = app("ck-x");
    a.dialog = Some(dialog(DialogKind::Add, 4));
    a.dialog.as_mut().unwrap().ck_open = true;
    a.popup_close_rect = Some(rect(60, 2, 3, 1));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 61, 2));
    assert!(!a.dialog.as_ref().unwrap().ck_open, "关闭钮只收下拉");
    assert!(a.dialog.is_some(), "对话框保留");
    assert!(!a.x_press, "不进入关闭按压态");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_proxy_open_close_rect_only_closes_popup() {
    let mut a = app("proxy-x");
    a.dialog = Some(dialog(DialogKind::Add, 6));
    a.dialog.as_mut().unwrap().proxy_open = true;
    a.popup_close_rect = Some(rect(60, 2, 3, 1));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 61, 2));
    assert!(!a.dialog.as_ref().unwrap().proxy_open, "关闭钮只收代理下拉");
    assert!(a.dialog.is_some());
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_proxy_item_click_sets_selection() {
    let mut a = app("proxy-item");
    a.dialog = Some(dialog(DialogKind::Add, 6));
    a.dialog.as_mut().unwrap().proxy_open = true;
    a.dlg_proxy_rects = vec![(rect(2, 7, 30, 1), 0), (rect(2, 8, 30, 1), 1)];
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 8));
    let d = a.dialog.as_ref().unwrap();
    assert_eq!(d.proxy_sel, 1, "点选代理项 1");
    assert!(!d.proxy_open, "选择后收起");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_proxy_click_outside_closes_popup() {
    let mut a = app("proxy-out");
    a.dialog = Some(dialog(DialogKind::Add, 6));
    a.dialog.as_mut().unwrap().proxy_open = true;
    a.dialog.as_mut().unwrap().proxy_sel = 2;
    a.dlg_proxy_rects = vec![(rect(2, 7, 30, 1), 0)];
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 20));
    let d = a.dialog.as_ref().unwrap();
    assert!(!d.proxy_open, "点外收起代理下拉");
    assert_eq!(d.proxy_sel, 2, "点外不改选择");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_seq_field_toggles_sequential() {
    let mut a = app("seq");
    a.dialog = Some(dialog(DialogKind::AddBt, 7));
    let before = a.dialog.as_ref().unwrap().sequential;
    a.dlg_field_rects = vec![(rect(2, 7, 30, 1), 7)];
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 7));
    assert_ne!(
        a.dialog.as_ref().unwrap().sequential,
        before,
        "顺序下载字段点击必须翻转"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_scroll_cookies_area_scrolls_cookies() {
    let mut a = app("dlg-ck-scroll");
    a.dialog = Some(dialog(DialogKind::Add, 0));
    a.dialog
        .as_mut()
        .unwrap()
        .cookies
        .set_text("a\nb\nc\nd\ne\nf\ng\nh\ni\nj");
    a.dialog.as_mut().unwrap().cookies.max_scroll = 5;
    a.dlg_cookies_area = Some(rect(2, 6, 30, 3));
    let before = a.dialog.as_ref().unwrap().cookies.view;
    a.on_mouse(mev(MouseEventKind::ScrollDown, 5, 7));
    let after = a.dialog.as_ref().unwrap().cookies.view;
    assert!(after > before, "cookie 区滚轮下滚必须推进视图");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_scroll_bt_area_disables_follow() {
    let mut a = app("dlg-bt-scroll");
    a.dialog = Some(bt_dialog(DialogKind::AddBt));
    seed_bt_tree(a.dialog.as_mut().unwrap());
    a.dialog.as_mut().unwrap().bt_follow = true;
    a.dlg_bt_area = Some(rect(2, 6, 30, 3));
    a.on_mouse(mev(MouseEventKind::ScrollUp, 5, 7));
    assert!(
        !a.dialog.as_ref().unwrap().bt_follow,
        "BT 区滚轮必须关闭 follow"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_scroll_left_right_trackers_horizontal() {
    let mut a = app("dlg-hscroll");
    a.dialog = Some(dialog(DialogKind::AddBt, 0));
    a.dialog
        .as_mut()
        .unwrap()
        .trackers
        .set_text("udp://very-long-host.example/announce/track");
    a.dialog.as_mut().unwrap().trackers.max_scroll_x = 5;
    a.dlg_trackers_area = Some(rect(2, 6, 30, 3));
    let before = a.dialog.as_ref().unwrap().trackers.view_x;
    a.on_mouse(mev(MouseEventKind::ScrollRight, 5, 7));
    let after = a.dialog.as_ref().unwrap().trackers.view_x;
    assert!(after > before, "trackers 区横向滚轮必须推进水平视图");
    a.dialog.as_mut().unwrap().trackers.scroll_x_to(3);
    a.on_mouse(mev(MouseEventKind::ScrollLeft, 5, 7));
    assert_eq!(
        a.dialog.as_ref().unwrap().trackers.view_x,
        2,
        "trackers 区横向左滚必须回退一格"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_scrollbar_press_in_dialog() {
    let mut a = app("dlg-sb");
    a.dialog = Some(dialog(DialogKind::Add, 0));
    a.dialog
        .as_mut()
        .unwrap()
        .cookies
        .set_text("a\nb\nc\nd\ne\nf\ng\nh\ni\nj");
    let bar = Bar::vertical(rect(30, 6, 1, 6), 10, 3, 0);
    a.dlg_cookies_sb = Some(bar);
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 30, 7));
    assert!(a.sb_pressed.is_some(), "对话框滚动条箭头必须进入按压态");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_down_blank_sets_drag() {
    let mut a = app("dlg-drag0");
    a.dialog = Some(dialog(DialogKind::Add, 0));
    a.dlg_area = Some(rect(2, 2, 60, 20));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 20, 10));
    assert!(a.dlg_drag.is_some(), "空白区按下必须建立拖拽锚点");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_drag_moves_window_and_up_clears() {
    let mut a = app("dlg-drag1");
    a.dialog = Some(dialog(DialogKind::Add, 0));
    a.dlg_area = Some(rect(2, 2, 60, 20));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 20, 10));
    a.on_mouse(mev(MouseEventKind::Drag(MouseButton::Left), 25, 12));
    assert_eq!(a.dlg_pos, Some((7, 4)), "拖拽必须移动窗口");
    a.on_mouse(mev(MouseEventKind::Up(MouseButton::Left), 25, 12));
    assert!(a.dlg_drag.is_none(), "抬起必须清拖拽锚点");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_drag_x_press_follows_close_rect() {
    let mut a = app("dlg-xdrag");
    a.dialog = Some(dialog(DialogKind::Add, 0));
    a.popup_close_rect = Some(rect(60, 2, 3, 1));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 61, 2));
    assert!(a.x_press, "关闭钮按下进入按压态");
    a.on_mouse(mev(MouseEventKind::Drag(MouseButton::Left), 5, 10));
    assert!(!a.x_press, "拖离关闭钮取消按压态");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_field_cookies_click_sets_cursor() {
    let mut a = app("ck-click");
    a.dialog = Some(bt_dialog(DialogKind::Add));
    a.dialog.as_mut().unwrap().focus = 7;
    a.dlg_field_rects = vec![(rect(2, 6, 30, 3), 7)];
    a.dlg_cookies_area = Some(rect(2, 7, 30, 2));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 8));
    assert_eq!(a.dialog.as_ref().unwrap().focus, 7, "cookie 字段点击聚焦");
    assert_eq!(
        a.dialog.as_ref().unwrap().cookies.row,
        1,
        "cookie 区第二行点击落第二行光标"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_field_trackers_click_sets_cursor() {
    let mut a = app("tr-click");
    a.dialog = Some(bt_dialog(DialogKind::AddBt));
    a.dialog.as_mut().unwrap().focus = 8;
    a.dlg_field_rects = vec![(rect(2, 6, 30, 3), 8)];
    a.dlg_trackers_area = Some(rect(2, 7, 30, 2));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 8));
    assert_eq!(a.dialog.as_ref().unwrap().focus, 8, "tracker 字段点击聚焦");
    assert_eq!(
        a.dialog.as_ref().unwrap().trackers.row,
        1,
        "tracker 区第二行点击落第二行光标"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_main_footer_press_release_runs_command() {
    let mut a = app("footer-run");
    a.footer_cmd_rects = vec![(rect(0, 20, 10, 1), 0)];
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 20));
    assert_eq!(a.footer_press, Some(0), "按下登记 footer 按压");
    assert!(a.footer_flash.is_some(), "按下登记闪烁");
    a.on_mouse(mev(MouseEventKind::Up(MouseButton::Left), 5, 20));
    assert!(a.cmd_open, "同钮抬起必须执行 footer 命令（0 = 命令窗）");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_main_footer_release_off_button_does_not_run() {
    let mut a = app("footer-off");
    a.footer_cmd_rects = vec![(rect(0, 20, 10, 1), 0)];
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 20));
    a.on_mouse(mev(MouseEventKind::Up(MouseButton::Left), 50, 20));
    assert!(!a.cmd_open, "移出按钮抬起不得执行命令");
    assert!(a.footer_press.is_none(), "抬起清按压");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_main_tab_click_sets_filter_and_focus() {
    let mut a = app("tab");
    a.tab_rects = vec![(rect(0, 0, 10, 1), 1)];
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 0));
    assert_eq!(a.filter, 1, "页签点击切换过滤");
    assert_eq!(a.focus, Panel::List, "页签点击聚焦列表");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_main_scroll_over_conns_scrolls_conns_only() {
    let mut a = app("conns-scroll");
    a.conns_area = Some(rect(0, 10, 40, 5));
    a.visible_conns_rows = 2;
    a.conns_scroll = 0;
    a.scroll = 3;
    a.tasks.push(crate::app::testutil::dl_task(1, "t.bin"));
    a.on_mouse(mev(MouseEventKind::ScrollDown, 5, 12));
    assert_eq!(a.conns_scroll, 0, "连接不足一屏时下滚钳制");
    assert_eq!(a.scroll, 3, "连接区滚轮不影响任务列表滚动");
    a.on_mouse(mev(MouseEventKind::ScrollUp, 5, 12));
    assert_eq!(a.scroll, 3, "连接区上滚不影响任务列表");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_main_scroll_over_list_scrolls_list() {
    let mut a = app("list-scroll");
    a.list_area = Some(rect(0, 10, 40, 5));
    a.visible_rows = 2;
    for i in 0..6 {
        a.tasks.push(crate::app::testutil::dl_task(i + 1, "t.bin"));
    }
    a.scroll = 0;
    a.on_mouse(mev(MouseEventKind::ScrollDown, 5, 12));
    assert_eq!(a.scroll, 2, "列表区下滚推进任务列表");
    a.on_mouse(mev(MouseEventKind::ScrollUp, 5, 12));
    assert_eq!(a.scroll, 0, "列表区上滚回退");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_main_up_releases_scrollbar() {
    let mut a = app("sb-up");
    a.sb_drag = Some((SbKey::List, 3));
    a.on_mouse(mev(MouseEventKind::Up(MouseButton::Left), 5, 12));
    assert!(a.sb_drag.is_none(), "主界面抬起必须释放滚动条拖拽");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_val_scroll_uses_val_scrollbar() {
    let mut a = app("val-scroll");
    a.val_open = true;
    a.val_max_scroll = 5;
    a.val_scroll = 2;
    a.val_area = Some(rect(10, 5, 40, 10));
    a.on_mouse(mev(MouseEventKind::ScrollUp, 20, 10));
    assert_eq!(a.val_scroll, 1, "值窗滚轮上滚回退");
    a.on_mouse(mev(MouseEventKind::ScrollDown, 20, 10));
    assert_eq!(a.val_scroll, 2, "值窗滚轮下滚推进");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_val_close_x_latch_and_release() {
    let mut a = app("val-x");
    a.val_open = true;
    a.popup_close_rect = Some(rect(50, 5, 3, 1));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 51, 5));
    assert!(a.x_press, "值窗关闭钮按下");
    a.on_mouse(mev(MouseEventKind::Up(MouseButton::Left), 51, 5));
    assert!(!a.val_open, "值窗关闭钮抬起关闭");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_val_drag_moves_window() {
    let mut a = app("val-drag");
    a.val_open = true;
    a.val_area = Some(rect(10, 5, 40, 10));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 20, 10));
    a.on_mouse(mev(MouseEventKind::Drag(MouseButton::Left), 22, 11));
    assert_eq!(a.val_pos, Some((12, 6)), "值窗拖拽移动窗口");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_cmd_drag_moved_flag_only_on_change() {
    let mut a = app("cmd-drag");
    a.cmd_open = true;
    a.cmd_area = Some(rect(5, 5, 40, 10));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 10, 8));
    assert!(!a.cmd_drag_moved, "按下不标记移动");
    a.on_mouse(mev(MouseEventKind::Drag(MouseButton::Left), 12, 9));
    assert!(a.cmd_drag_moved, "位移拖拽标记移动");
    a.cmd_drag_moved = false;
    a.on_mouse(mev(MouseEventKind::Drag(MouseButton::Left), 12, 9));
    assert!(!a.cmd_drag_moved, "原位重复拖拽不重复标记");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_cmd_click_text_area_without_drag_sets_focus() {
    let mut a = app("cmd-text");
    a.cmd_open = true;
    a.cmd_area = Some(rect(5, 5, 40, 10));
    a.cmd_text_area = Some(rect(6, 6, 38, 3));
    a.cmd.set_text("alpha line\nbeta line\ngamma line");
    a.cmd_focus = 1;
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 10, 6));
    a.on_mouse(mev(MouseEventKind::Up(MouseButton::Left), 10, 6));
    assert_eq!(a.cmd_focus, 0, "点击文本区聚焦文本");
    assert_eq!(a.cmd.row, 0, "文本区首行点击光标落首行");
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 10, 7));
    a.on_mouse(mev(MouseEventKind::Up(MouseButton::Left), 10, 7));
    assert_eq!(a.cmd.row, 1, "文本区第二行点击光标落第二行");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_cmd_drag_x_press_follows_close_rect() {
    let mut a = app("cmd-xdrag");
    a.cmd_open = true;
    a.popup_close_rect = Some(rect(50, 5, 3, 1));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 51, 5));
    a.on_mouse(mev(MouseEventKind::Drag(MouseButton::Left), 5, 10));
    assert!(!a.x_press, "命令窗拖离关闭钮取消按压");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_err_btn_click_closes_window() {
    let mut a = app("err-btn");
    a.err_open = true;
    a.err_btn_rect = Some(rect(10, 15, 20, 1));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 15, 15));
    assert!(!a.err_open, "错误窗确认钮关闭窗口");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_err_up_close_x_closes_window() {
    let mut a = app("err-up");
    a.err_open = true;
    a.err_area = Some(rect(10, 5, 40, 10));
    a.popup_close_rect = Some(rect(50, 5, 3, 1));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 51, 5));
    assert!(a.x_press, "错误窗关闭钮按下进入按压态");
    a.on_mouse(mev(MouseEventKind::Up(MouseButton::Left), 51, 5));
    assert!(!a.err_open, "错误窗关闭钮抬起必须关闭窗口");
    assert!(a.err_drag.is_none(), "抬起清拖拽锚点");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_err_drag_moves_window() {
    let mut a = app("err-drag");
    a.err_open = true;
    a.err_area = Some(rect(10, 5, 40, 10));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 20, 10));
    a.on_mouse(mev(MouseEventKind::Drag(MouseButton::Left), 22, 11));
    assert_eq!(a.err_pos, Some((12, 6)), "错误窗拖拽移动窗口");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_entry_dispatches_by_popup_state() {
    let mut a = app("entry");
    a.val_open = true;
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 0, 0));
    assert_eq!(a.pointer, Some((0, 0)), "入口必须登记指针位置");

    a.val_open = false;
    a.about_open = true;
    a.popup_close_rect = Some(rect(60, 2, 3, 1));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 61, 2));
    assert!(a.x_press, "about 打开时分派到 about 处理器");

    a.about_open = false;
    a.x_press = false;
    a.help_open = true;
    a.popup_close_rect = Some(rect(60, 2, 3, 1));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 61, 2));
    assert!(a.x_press, "help 打开时分派到 help 处理器");

    a.help_open = false;
    a.x_press = false;
    a.cmd_open = true;
    a.popup_close_rect = Some(rect(60, 2, 3, 1));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 61, 2));
    assert!(a.x_press, "cmd 打开时分派到 cmd 处理器");

    a.cmd_open = false;
    a.x_press = false;
    a.err_open = true;
    a.popup_close_rect = Some(rect(60, 2, 3, 1));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 61, 2));
    assert!(a.x_press, "err 打开时分派到 err 处理器");
    a.shutdown().await;
}

#[test]
fn hard_scrollbar_hit_head_tail_track() {
    let bar = Bar::vertical(rect(0, 0, 1, 10), 100, 10, 0);
    assert!(matches!(bar.hit(0, 1), Some(Hit::Head)), "首行 = 头箭头");
    assert!(matches!(bar.hit(0, 8), Some(Hit::Tail)), "末行 = 尾箭头");
    assert!(bar.hit(0, 9).is_none(), "轨道外不命中");
}

#[tokio::test]
async fn hard_dialog_wheel_up_direction_cookies_and_trackers() {
    let mut a = app("wheel-up");
    a.dialog = Some(bt_dialog(DialogKind::Add));
    let d = a.dialog.as_mut().unwrap();
    d.cookies.set_text("1\n2\n3\n4\n5\n6\n7\n8\n9\n10");
    d.cookies.max_scroll = 5;
    d.cookies.scroll_down(3);
    d.trackers
        .set_text("u1\nu2\nu3\nu4\nu5\nu6\nu7\nu8\nu9\nu10");
    d.trackers.max_scroll = 5;
    d.trackers.scroll_down(3);
    a.dlg_cookies_area = Some(rect(2, 6, 30, 3));
    a.dlg_trackers_area = Some(rect(2, 12, 30, 3));
    a.on_mouse(mev(MouseEventKind::ScrollUp, 5, 7));
    assert_eq!(
        a.dialog.as_ref().unwrap().cookies.view,
        2,
        "cookie 区滚轮上滚必须回退视图（399:55 判据）"
    );
    a.on_mouse(mev(MouseEventKind::ScrollUp, 5, 13));
    assert_eq!(
        a.dialog.as_ref().unwrap().trackers.view,
        2,
        "tracker 区滚轮上滚必须回退视图（410:52 判据）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_btbtn_select_all_from_partial_state() {
    let mut a = btbtn_dialog_app("btbtn-partial");
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 14, 10));
    assert_eq!(a.dialog.as_ref().unwrap().bt_counts().0, 0);
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 4, 10));
    assert_eq!(
        a.dialog.as_ref().unwrap().bt_counts().0,
        2,
        "部分选中态下全选必须选中全部（508:25 判据）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_btfile_row_click_addbt_focus_is_two() {
    let mut a = btfile_row_app("btfile-focus");
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 20, 6));
    assert_eq!(
        a.dialog.as_ref().unwrap().focus,
        2,
        "AddBt 文件行点击必须置列表焦点 2（534:25 判据）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_btfile_checkbox_boundary_geometry() {
    for (tag, col, row, depth_click) in [("cb-a", 5, 6, 0), ("cb-b", 4, 8, 1), ("cb-c", 7, 6, 0)] {
        let mut a = app(tag);
        a.dialog = Some(bt_dialog(DialogKind::AddBt));
        seed_bt_tree(a.dialog.as_mut().unwrap());
        if depth_click == 1 {
            a.dialog.as_mut().unwrap().bt_tree[0].expanded = true;
            a.dlg_btfile_rects = vec![(rect(2, 6, 30, 1), 0), (rect(2, 8, 30, 1), 2)];
        } else {
            a.dlg_btfile_rects = vec![(rect(2, 6, 30, 1), 0)];
        }
        let before = a.dialog.as_ref().unwrap().bt_counts().0;
        a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), col, row));
        let d = a.dialog.as_ref().unwrap();
        if tag == "cb-a" {
            assert_ne!(
                d.bt_counts().0,
                before,
                "depth0 复选框窗内列 5 必须翻转选择而非展开（547:48 +→* 判据）"
            );
        } else if tag == "cb-b" {
            assert!(
                d.bt_rows()[2].1.expanded,
                "depth1 目录行列 4 在复选框窗外必须展开目录（547:48 +→- 判据）"
            );
        } else {
            assert!(
                d.bt_tree[0].expanded,
                "depth0 复选框窗右界列 7 必须视为窗外而展开（549:73 判据）"
            );
        }
        a.shutdown().await;
    }
}

#[tokio::test]
async fn hard_dialog_ck_field_modify_opens_dropdown() {
    let mut a = app("ck-modify");
    a.dialog = Some(dialog(DialogKind::Modify, 2));
    a.dlg_field_rects = vec![(rect(2, 7, 30, 1), 2)];
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 7));
    assert!(
        a.dialog.as_ref().unwrap().ck_open,
        "Modify 校验字段点击必须打开下拉（563:25 判据）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_proxy_field_routes_by_kind() {
    for (tag, kind, idx) in [
        ("proxy-modify", DialogKind::Modify, 4),
        ("proxy-addbt", DialogKind::AddBt, 6),
        ("proxy-modifybt", DialogKind::ModifyBt, 4),
    ] {
        let mut a = app(tag);
        a.dialog = Some(dialog(kind, idx));
        a.dlg_field_rects = vec![(rect(2, 7, 30, 1), idx)];
        a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 7));
        assert!(
            a.dialog.as_ref().unwrap().proxy_open,
            "{tag} 代理字段必须按 kind 路由打开下拉（568/569/570 判据）"
        );
        a.shutdown().await;
    }
}

#[tokio::test]
async fn hard_dialog_seq_field_modifybt_toggles() {
    let mut a = app("seq-modifybt");
    a.dialog = Some(dialog(DialogKind::ModifyBt, 5));
    let before = a.dialog.as_ref().unwrap().sequential;
    a.dlg_field_rects = vec![(rect(2, 7, 30, 1), 5)];
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 7));
    assert_ne!(
        a.dialog.as_ref().unwrap().sequential,
        before,
        "ModifyBt 顺序下载字段点击必须翻转（575:25 判据）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_field_rect_boundary_no_action() {
    let mut a = app("field-boundary");
    a.dialog = Some(dialog(DialogKind::Add, 0));
    a.dlg_field_rects = vec![(rect(2, 6, 30, 3), 7)];
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 32, 7));
    assert_eq!(
        a.dialog.as_ref().unwrap().focus,
        0,
        "字段矩形右界外 1 列点击不得命中（rect_hit 边界护栏）"
    );
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 9));
    assert_eq!(
        a.dialog.as_ref().unwrap().focus,
        0,
        "字段矩形下界外 1 行点击不得命中（rect_hit 边界护栏）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_cookies_click_row_offset() {
    let mut a = app("ck-row");
    a.dialog = Some(bt_dialog(DialogKind::Add));
    a.dialog.as_mut().unwrap().focus = 7;
    a.dlg_field_rects = vec![(rect(2, 6, 30, 5), 7)];
    a.dialog.as_mut().unwrap().cookies.set_text("a\nb\nc\nd\ne");
    a.dlg_cookies_area = Some(rect(2, 7, 30, 4));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 10));
    assert_eq!(
        a.dialog.as_ref().unwrap().cookies.row,
        3,
        "cookie 区第 4 行点击必须落第 3 行光标（595:58 判据）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_cookies_guard_skips_out_of_area() {
    let mut a = app("ck-guard");
    a.dialog = Some(bt_dialog(DialogKind::Add));
    a.dialog.as_mut().unwrap().focus = 7;
    a.dlg_field_rects = vec![(rect(2, 6, 30, 7), 7)];
    a.dialog
        .as_mut()
        .unwrap()
        .cookies
        .set_text("1\n2\n3\n4\n5\n6\n7\n8\n9\n10");
    a.dlg_cookies_area = Some(rect(2, 7, 30, 4));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 6));
    assert_eq!(
        a.dialog.as_ref().unwrap().cookies.row,
        9,
        "cookie 字段命中必须聚焦到末行，区上方点击不得改位（592 判据）"
    );
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 11));
    assert_eq!(
        a.dialog.as_ref().unwrap().cookies.row,
        9,
        "cookie 区下界外 1 行点击不得改位（592 判据）"
    );
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 12));
    assert_eq!(
        a.dialog.as_ref().unwrap().cookies.row,
        9,
        "cookie 区下界外 2 行点击不得改位（592 判据）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_trackers_guard_and_offset() {
    let mut a = app("tr-guard");
    a.dialog = Some(bt_dialog(DialogKind::AddBt));
    a.dialog.as_mut().unwrap().focus = 8;
    a.dlg_field_rects = vec![(rect(2, 6, 30, 7), 8)];
    a.dialog
        .as_mut()
        .unwrap()
        .trackers
        .set_text("u1\nu2\nu3\nu4\nu5\nu6\nu7\nu8\nu9\nu10");
    a.dlg_trackers_area = Some(rect(2, 7, 30, 4));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 6));
    assert_eq!(
        a.dialog.as_ref().unwrap().trackers.row,
        9,
        "tracker 字段命中必须聚焦到末行，区外点击不得改位（600 判据）"
    );
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 11));
    assert_eq!(
        a.dialog.as_ref().unwrap().trackers.row,
        9,
        "tracker 区下界外 1 行点击不得改位（600:54 判据）"
    );
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 12));
    assert_eq!(
        a.dialog.as_ref().unwrap().trackers.row,
        9,
        "tracker 区下界外 2 行点击不得改位（600 判据）"
    );
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 10));
    assert_eq!(
        a.dialog.as_ref().unwrap().trackers.row,
        3,
        "tracker 区第 4 行点击必须落第 3 行光标（602:61 判据）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_main_drag_moves_scrollbar() {
    let mut a = app("sb-drag");
    for i in 0..6 {
        a.tasks.push(crate::app::testutil::dl_task(i + 1, "t.bin"));
    }
    a.visible_rows = 2;
    a.scroll = 0;
    a.list_scrollbar = Some(Bar::vertical(rect(39, 10, 1, 10), 6, 2, 0));
    a.sb_drag = Some((SbKey::List, 0));
    a.on_mouse(mev(MouseEventKind::Drag(MouseButton::Left), 39, 14));
    assert!(a.scroll > 0, "主列表滚动条拖拽必须推进滚动（677:13 判据）");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_main_footer_flash_window_in_future() {
    let mut a = app("footer-flash");
    a.footer_cmd_rects = vec![(rect(0, 20, 10, 1), 0)];
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 20));
    let (_, due) = a.footer_flash.expect("按下必须登记闪烁窗（707:57 判据）");
    assert!(
        due > std::time::Instant::now(),
        "闪烁窗口必须落在未来（707:57 +→- 判据）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_main_conns_area_row_boundary() {
    let mut a = app("conns-boundary");
    a.conns_area = Some(rect(0, 10, 40, 5));
    a.focus = Panel::List;
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 15));
    assert_eq!(
        a.focus,
        Panel::List,
        "连接区下界外 1 行点击不得改焦点（771:46 判据）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_main_list_boundary_no_select() {
    let mut a = app("list-boundary");
    for i in 0..3 {
        a.tasks.push(crate::app::testutil::dl_task(i + 1, "t.bin"));
    }
    a.list_area = Some(rect(0, 10, 40, 16));
    a.focus = Panel::Conns;
    a.selected = 0;
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 40, 11));
    assert_eq!(
        a.focus,
        Panel::Conns,
        "任务列表右界外 1 列点击不得命中（793 判据）"
    );
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 26));
    assert_eq!(
        a.focus,
        Panel::Conns,
        "任务列表下界外 1 行点击不得命中（794 判据）"
    );
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 25));
    assert_ne!(
        a.selected, 3,
        "列表末项后空槽点击不得选中越界项（799:23 判据）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_main_up_release_boundary_no_cmd() {
    let mut a = app("footer-boundary");
    a.footer_cmd_rects = vec![(rect(0, 20, 10, 1), 0)];
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 20));
    a.on_mouse(mev(MouseEventKind::Up(MouseButton::Left), 10, 20));
    assert!(!a.cmd_open, "按钮右界外 1 列抬起不得执行命令（814 判据）");
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 20));
    a.on_mouse(mev(MouseEventKind::Up(MouseButton::Left), 5, 21));
    assert!(
        !a.cmd_open,
        "按钮下界外 1 行抬起不得执行命令（814:30 判据）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_main_conns_scroll_advances_step() {
    let mut a = app("conns-step");
    a.tasks.push(crate::app::testutil::task_with_conns(
        1,
        "c.bin",
        crate::model::TaskState::Downloading,
        6,
    ));
    a.selected = 0;
    a.conns_area = Some(rect(0, 10, 40, 5));
    a.visible_conns_rows = 2;
    a.conns_scroll = 0;
    a.on_mouse(mev(MouseEventKind::ScrollDown, 5, 12));
    assert_eq!(
        a.conns_scroll, 2,
        "连接区下滚必须推进 2 行（831:56 +→* 判据）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_pointer_in_boundary_collapses_without_xpress() {
    let mut a = app("ptr-boundary");
    a.dialog = Some(dialog(DialogKind::Add, 4));
    a.dialog.as_mut().unwrap().ck_open = true;
    a.dialog.as_mut().unwrap().proxy_open = true;
    a.popup_close_rect = Some(rect(60, 2, 3, 1));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 63, 2));
    let d = a.dialog.as_ref().unwrap();
    assert!(
        !d.ck_open && d.proxy_open,
        "关闭钮右界外 1 列必须走点外收起且不清代理下拉（847:23 判据）"
    );
    assert!(!a.x_press, "界外点击不得进入关闭按压态（847:23 判据）");
    a.dialog.as_mut().unwrap().ck_open = true;
    a.dialog.as_mut().unwrap().proxy_open = true;
    a.x_press = false;
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 61, 3));
    let d = a.dialog.as_ref().unwrap();
    assert!(
        !d.ck_open && d.proxy_open,
        "关闭钮下界外 1 行必须走点外收起且不清代理下拉（847:70 判据）"
    );
    assert!(!a.x_press, "界外点击不得进入关闭按压态（847:70 判据）");
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_btfile_rect_boundary_no_hit() {
    let mut a = app("btfile-boundary");
    a.dialog = Some(bt_dialog(DialogKind::AddBt));
    seed_bt_tree(a.dialog.as_mut().unwrap());
    a.dialog.as_mut().unwrap().bt_cursor = 5;
    a.dlg_btfile_rects = vec![(rect(2, 6, 30, 1), 0)];
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 32, 6));
    assert_eq!(
        a.dialog.as_ref().unwrap().bt_cursor,
        5,
        "文件行矩形右界外 1 列点击不得命中（527:41 判据）"
    );
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 7));
    assert_eq!(
        a.dialog.as_ref().unwrap().bt_cursor,
        5,
        "文件行矩形下界外 1 行点击不得命中（529:38 判据）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn hard_dialog_btfile_checkbox_geometry_offset_x3() {
    let mut a = app("btfile-cb-x3");
    a.dialog = Some(bt_dialog(DialogKind::AddBt));
    seed_bt_tree(a.dialog.as_mut().unwrap());
    a.dlg_btfile_rects = vec![(rect(3, 6, 30, 1), 0)];
    let before = a.dialog.as_ref().unwrap().bt_counts().0;
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 5, 6));
    assert_ne!(
        a.dialog.as_ref().unwrap().bt_counts().0,
        before,
        "x=3 几何下 depth0 复选框首列点击必须翻转选择（547:44 +→* 判据）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn meta_mouse_down_inside_sets_drag_origin() {
    let mut a = app("meta-down-origin");
    a.meta_open = true;
    a.meta_area = Some(rect(10, 5, 40, 8));
    a.meta_btn_rect = Some(rect(45, 5, 3, 1));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 16, 7));
    assert_eq!(
        a.meta_drag,
        Some((6, 2)),
        "meta 窗内按下必须记录相对窗原点的拖拽起点（225:13 判据）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn meta_mouse_click_close_button_closes() {
    let mut a = app("meta-btn-close");
    a.meta_open = true;
    a.meta_area = Some(rect(10, 5, 40, 8));
    a.meta_btn_rect = Some(rect(45, 5, 3, 1));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 46, 5));
    assert!(
        !a.meta_open,
        "点击 meta 关闭按钮必须关闭元数据窗口（224:9 判据）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn meta_mouse_drag_moves_window() {
    let mut a = app("meta-drag-move");
    a.meta_open = true;
    a.meta_area = Some(rect(10, 5, 40, 8));
    a.meta_btn_rect = Some(rect(45, 5, 3, 1));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 12, 6));
    a.on_mouse(mev(MouseEventKind::Drag(MouseButton::Left), 17, 9));
    assert_eq!(
        a.meta_pos,
        Some((15, 8)),
        "按下后拖拽必须把窗口位置更新为落点减起点（237:13/247:9 判据）"
    );
    a.shutdown().await;
}

#[tokio::test]
async fn meta_mouse_up_releases_drag() {
    let mut a = app("meta-up-release");
    a.meta_open = true;
    a.meta_area = Some(rect(10, 5, 40, 8));
    a.meta_btn_rect = Some(rect(45, 5, 3, 1));
    a.on_mouse(mev(MouseEventKind::Down(MouseButton::Left), 12, 6));
    assert_eq!(a.meta_drag, Some((2, 1)), "前置：按下已设拖拽起点");
    a.on_mouse(mev(MouseEventKind::Up(MouseButton::Left), 20, 10));
    assert!(a.meta_drag.is_none(), "抬臂必须清空拖拽起点（238:13 判据）");
    a.shutdown().await;
}
