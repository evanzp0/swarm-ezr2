use crossterm::event::{KeyCode, KeyModifiers};

use super::testutil::make_app_in;
use super::{App, DialogKind};

fn app(tag: &str) -> App {
    make_app_in("ezr-cmdhard", tag)
}

fn armed(a: &mut App, text: &str) {
    a.cmd_open = true;
    a.toast = None;
    a.cmd.set_text(text);
    let end = a.cmd.line().value.chars().count();
    a.cmd.line_mut().set_cursor(end);
}

#[tokio::test]
async fn completion_skips_https_url_token() {
    let mut a = app("skiphttps");
    armed(&mut a, "https://example.com/f.bin");
    let before = a.cmd.line().value.clone();
    a.cmd_complete_path();
    assert_eq!(
        a.cmd.line().value,
        before,
        "https URL token 属跳过类：命令行保持不变"
    );
    assert!(
        a.toast.is_none(),
        "https URL token 跳过补全应静默：无 toast"
    );
}

#[tokio::test]
async fn completion_skips_http_url_token() {
    let mut a = app("skiphttp");
    armed(&mut a, "http://example.com/f.bin");
    let before = a.cmd.line().value.clone();
    a.cmd_complete_path();
    assert_eq!(
        a.cmd.line().value,
        before,
        "http URL token 属跳过类：命令行保持不变"
    );
    assert!(a.toast.is_none(), "http URL token 跳过补全应静默：无 toast");
}

#[tokio::test]
async fn completion_skips_empty_token() {
    let mut a = app("skipempty");
    armed(&mut a, "");
    let before = a.cmd.line().value.clone();
    a.cmd_complete_path();
    assert_eq!(
        a.cmd.line().value,
        before,
        "空 token 属跳过类：命令行保持不变"
    );
    assert!(a.toast.is_none(), "空 token 跳过补全应静默：无 toast");
}

#[tokio::test]
async fn completion_dot_prefix_completes_hidden_lcp_with_listing_toast() {
    let mut a = app("comphid");
    let dir = crate::model::testenv::uniq_tmp_dir("ezr-cmdhard-comphid");
    std::fs::write(dir.join(".abc"), b"x").unwrap();
    std::fs::write(dir.join(".abd"), b"x").unwrap();
    armed(&mut a, &format!("{}/.a", dir.display()));
    a.cmd_complete_path();
    assert_eq!(
        a.cmd.line().value,
        format!("{}/.ab", dir.display()),
        "点前缀进入隐含文件补全：行内联为公共前缀"
    );
    assert_eq!(
        a.toast.as_deref(),
        Some(".abc  .abd"),
        "多候选 toast 精确列出全部候选（无省略后缀）"
    );
}

#[tokio::test]
async fn completion_toast_lists_five_names_and_counts_the_rest() {
    let mut a = app("complist");
    let dir = crate::model::testenv::uniq_tmp_dir("ezr-cmdhard-complist");
    for name in ["f1", "f2", "f3", "f4", "f5", "f6"] {
        std::fs::write(dir.join(name), b"x").unwrap();
    }
    armed(&mut a, &format!("{}/f", dir.display()));
    a.cmd_complete_path();
    assert_eq!(a.cmd.line().value, format!("{}/f", dir.display()));
    assert_eq!(
        a.toast.as_deref(),
        Some("f1  f2  f3  f4  f5 等 6 项"),
        "超过 5 个候选：列出前 5 并给出总数后缀"
    );
}

#[tokio::test]
async fn tilde_token_attempts_completion_with_no_match_toast() {
    let mut a = app("tilde");
    armed(&mut a, "~cmdhardmissing");
    a.cmd_complete_path();
    assert_eq!(
        a.toast.as_deref(),
        Some("无匹配：~cmdhardmissing"),
        "~ 前缀 token 属路径形态：应尝试补全并报告无匹配"
    );
}

#[tokio::test]
async fn err_key_esc_closes_error_window_and_clears_message() {
    let mut a = app("errkey");
    a.open_error_window("boom");
    assert!(a.err_open, "前置：错误窗已打开");
    a.on_err_key(KeyCode::Esc);
    assert!(!a.err_open, "Esc 关闭错误窗");
    assert_eq!(a.err_msg, "", "关闭错误窗时清空错误消息");
}

#[tokio::test]
async fn add_dialog_from_url_prefills_dir_and_url() {
    let mut a = app("adddlg");
    a.open_add_dialog_with("https://example.com/f.bin");
    let d = a.dialog.as_ref().expect("URL 输入应打开 Add 对话框");
    assert_eq!(d.kind, DialogKind::Add, "Add 对话框 kind 恒为 Add");
    assert_eq!(d.url.value, "https://example.com/f.bin", "url 预填输入原文");
    assert_eq!(
        d.dir.value,
        crate::model::config::default_save_dir_prefill(&a.cfg),
        "dir 预填配置链默认保存目录"
    );
}

#[tokio::test]
async fn newline_at_cap_warns_with_max_lines_toast() {
    let mut a = app("nlcap");
    a.cmd_open = true;
    a.toast = None;
    while a.cmd.newline() {}
    a.on_cmd_key(KeyCode::Enter, KeyModifiers::SHIFT);
    assert_eq!(
        a.toast.as_deref(),
        Some(format!("⚠ 命令窗口最多 {} 行", crate::multiline::MULTI_MAX_LINES).as_str()),
        "换行达上限：告警 toast 文案精确"
    );
}

#[tokio::test]
async fn nav_left_right_move_cursor_within_line() {
    let mut a = app("navlr");
    armed(&mut a, "abcd");
    a.on_cmd_key(KeyCode::Left, KeyModifiers::NONE);
    assert_eq!(a.cmd.line().cursor, 3, "Left 左移一格");
    a.on_cmd_key(KeyCode::Left, KeyModifiers::NONE);
    assert_eq!(a.cmd.line().cursor, 2, "Left 再左移一格");
    a.on_cmd_key(KeyCode::Right, KeyModifiers::NONE);
    assert_eq!(a.cmd.line().cursor, 3, "Right 右移一格");
}

#[tokio::test]
async fn nav_home_jumps_to_first_and_end_to_last() {
    let mut a = app("navhe");
    armed(&mut a, "ab");
    a.on_cmd_key(KeyCode::Enter, KeyModifiers::SHIFT);
    a.on_cmd_key(KeyCode::Home, KeyModifiers::NONE);
    assert_eq!(a.cmd.row, 0, "前置：Home 已回首行");
    a.on_cmd_key(KeyCode::End, KeyModifiers::NONE);
    assert_eq!(a.cmd.row, 1, "End 跳到末行");
    a.on_cmd_key(KeyCode::Home, KeyModifiers::NONE);
    assert_eq!(a.cmd.row, 0, "Home 跳回首行");
    assert_eq!(a.cmd.row, 0, "Home 跳到首行");
    assert_eq!(a.cmd.line().cursor, 0, "Home 回到行首");
}

#[tokio::test]
async fn nav_up_down_move_row() {
    let mut a = app("navud");
    armed(&mut a, "ab");
    a.on_cmd_key(KeyCode::Enter, KeyModifiers::SHIFT);
    a.on_cmd_key(KeyCode::Char('c'), KeyModifiers::NONE);
    a.on_cmd_key(KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(a.cmd.row, 1, "前置：光标在第二行");
    a.cmd.text_w = 80;
    a.on_cmd_key(KeyCode::Up, KeyModifiers::NONE);
    assert_eq!(a.cmd.row, 0, "Up 上移一行");
    a.on_cmd_key(KeyCode::Down, KeyModifiers::NONE);
    assert_eq!(a.cmd.row, 1, "Down 下移一行");
}

#[tokio::test]
async fn nav_backspace_removes_char_before_cursor() {
    let mut a = app("navbs");
    armed(&mut a, "abcd");
    a.on_cmd_key(KeyCode::Backspace, KeyModifiers::NONE);
    assert_eq!(a.cmd.line().value, "abc", "Backspace 删除光标前字符");
    assert_eq!(a.cmd.line().cursor, 3, "Backspace 光标随退");
}

#[tokio::test]
async fn nav_delete_removes_char_at_cursor() {
    let mut a = app("navdel");
    armed(&mut a, "abcd");
    a.cmd.line_mut().set_cursor(1);
    a.on_cmd_key(KeyCode::Delete, KeyModifiers::NONE);
    assert_eq!(a.cmd.line().value, "acd", "Delete 删除光标处字符");
    assert_eq!(a.cmd.line().cursor, 1, "Delete 光标不随移");
}

#[tokio::test]
async fn q_closes_cmd_window_at_result_focus() {
    let mut a = app("qclose");
    armed(&mut a, "x");
    a.on_cmd_key(KeyCode::Tab, KeyModifiers::NONE);
    assert_eq!(a.cmd_focus, 1, "前置：Tab 切到结果焦点");
    a.on_cmd_key(KeyCode::Char('q'), KeyModifiers::NONE);
    assert!(!a.cmd_open, "结果焦点下 q 关闭命令窗");
}

#[tokio::test]
async fn q_at_input_focus_inserts_letter_without_closing() {
    let mut a = app("qtype");
    armed(&mut a, "");
    a.on_cmd_key(KeyCode::Char('q'), KeyModifiers::NONE);
    assert!(a.cmd_open, "输入焦点下 q 不关闭命令窗");
    assert_eq!(a.cmd.line().value, "q", "输入焦点下 q 作为字符插入");
}

#[tokio::test]
async fn chars_insert_at_input_focus_and_ignored_at_result_focus() {
    let mut a = app("charfocus");
    armed(&mut a, "");
    a.on_cmd_key(KeyCode::Char('x'), KeyModifiers::NONE);
    assert_eq!(a.cmd.line().value, "x", "输入焦点下字符插入");
    a.on_cmd_key(KeyCode::Tab, KeyModifiers::NONE);
    a.on_cmd_key(KeyCode::Char('y'), KeyModifiers::NONE);
    assert_eq!(a.cmd.line().value, "x", "结果焦点下字符不插入");
}

#[tokio::test]
async fn control_chars_are_never_inserted() {
    let mut a = app("ctrlchar");
    armed(&mut a, "");
    a.on_cmd_key(KeyCode::Char('\u{1}'), KeyModifiers::NONE);
    assert_eq!(a.cmd.line().value, "", "控制字符不作为文本插入");
}

#[tokio::test]
async fn tab_toggles_focus_without_cursor_end_and_backtab_resets() {
    let mut a = app("tabfocus");
    armed(&mut a, "abc");
    a.cmd.line_mut().set_cursor(0);
    a.on_cmd_key(KeyCode::Tab, KeyModifiers::NONE);
    assert_eq!(a.cmd_focus, 1, "Tab 切到结果焦点");
    assert_eq!(a.cmd.line().cursor, 0, "切入结果焦点不动输入光标");
    a.on_cmd_key(KeyCode::BackTab, KeyModifiers::NONE);
    assert_eq!(a.cmd_focus, 0, "BackTab 回到输入焦点");
}

#[tokio::test]
async fn paste_appends_text_at_cursor() {
    let mut a = app("paste");
    armed(&mut a, "ab");
    a.cmd_paste("cd");
    assert_eq!(a.cmd.line().value, "abcd", "粘贴在光标处插入");
    assert_eq!(a.cmd.line().cursor, 4, "粘贴后光标随进");
}

#[tokio::test]
async fn multi_dir_completion_inlines_prefix_without_slash() {
    let mut a = app("compdirs");
    let dir = crate::model::testenv::uniq_tmp_dir("ezr-cmdhard-compdirs");
    std::fs::create_dir(dir.join("d1")).unwrap();
    std::fs::create_dir(dir.join("d2")).unwrap();
    armed(&mut a, &format!("{}/d", dir.display()));
    a.cmd_complete_path();
    assert_eq!(
        a.cmd.line().value,
        format!("{}/d", dir.display()),
        "多目录候选：内联公共前缀且不补斜杠"
    );
    assert_eq!(a.toast.as_deref(), Some("d1  d2"), "多候选 toast 列出目录");
}

#[tokio::test]
async fn completion_after_space_completes_second_token() {
    let mut a = app("compspace");
    let dir = crate::model::testenv::uniq_tmp_dir("ezr-cmdhard-compspace");
    std::fs::write(dir.join("f1"), b"x").unwrap();
    armed(&mut a, &format!("https://x {}/f", dir.display()));
    a.cmd_complete_path();
    assert_eq!(
        a.cmd.line().value,
        format!("https://x {}/f1", dir.display()),
        "空白后 token 定界精确：第二段独立补全"
    );
}

#[tokio::test]
async fn single_line_confirm_has_no_ignored_lines_warning() {
    let mut a = app("confirm1");
    armed(&mut a, "https://example.com/f.bin");
    a.on_cmd_key(KeyCode::Enter, KeyModifiers::NONE);
    assert!(a.toast.is_none(), "单行确认不产生「其余行已忽略」告警");
    assert!(a.dialog.is_some(), "URL 确认打开 Add 对话框");
    assert!(!a.cmd_open, "确认后命令窗关闭");
}

#[tokio::test]
async fn ctrl_unbound_char_confirms_nothing_and_types_letter() {
    let mut a = app("ctrlx");
    armed(&mut a, "");
    a.on_cmd_key(KeyCode::Char('x'), KeyModifiers::CONTROL);
    assert!(a.cmd_open, "Ctrl+未绑定字符不触发确认");
    assert_eq!(a.cmd.line().value, "x", "Ctrl+未绑定字符按普通字符插入");
}
