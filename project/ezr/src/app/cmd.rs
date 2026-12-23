use crossterm::event::{KeyCode, KeyModifiers};

use super::{App, Dialog, DialogKind};
use crate::textfield::TextInput;

#[must_use]
pub(crate) fn torrent_path_like(token: &str) -> bool {
    token.ends_with(".torrent")
        && (token.starts_with('/')
            || token.starts_with("./")
            || token.starts_with("../")
            || token.starts_with("~/")
            || token.starts_with('~')
            || token.contains('/'))
}

impl App {
    pub fn open_cmd_window(&mut self) {
        self.cmd_open = true;
        self.cmd.reset();
        self.cmd_focus = 0;
        self.cmd_pos = None;
        self.cmd_drag = None;
        self.cmd_drag_moved = false;
    }

    pub fn close_cmd_window(&mut self) {
        self.cmd_open = false;
        self.cmd_area = None;
        self.cmd_pos = None;
        self.cmd_drag = None;
    }

    pub fn open_error_window(&mut self, msg: &str) {
        self.err_open = true;
        self.err_msg = msg.to_string();
        self.err_pos = None;
        self.err_drag = None;
        self.err_area = None;
        self.err_btn_rect = None;
    }

    pub fn close_error_window(&mut self) {
        self.err_open = false;
        self.err_msg = String::new();
        self.err_pos = None;
        self.err_drag = None;
        self.err_area = None;
        self.err_btn_rect = None;
    }

    pub(crate) fn on_err_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q') | KeyCode::Char('Q') => {
                self.close_error_window()
            }
            _ => {}
        }
    }

    pub(crate) fn open_add_dialog_with(&mut self, prefill: &str) {
        let proto = crate::model::protocol_of_url(prefill);
        let def_conns = if proto.is_bt() {
            self.cfg.bt_concurrency
        } else {
            self.cfg.http_concurrency
        };
        self.set_dialog(Dialog {
            kind: DialogKind::Add,
            url: TextInput::with_value(prefill),
            dir: TextInput::with_value(crate::model::config::default_save_dir_prefill(&self.cfg)),
            conns: TextInput::with_value(def_conns.to_string()),
            down_limit: TextInput::with_value(super::dialogs::fmt_speed_limit(
                self.cfg.task_max_download_speed,
            )),
            up_limit: TextInput::with_value(super::dialogs::fmt_speed_limit(
                self.cfg.task_max_upload_speed,
            )),
            down_prefill: self.cfg.task_max_download_speed,
            up_prefill: self.cfg.task_max_upload_speed,
            proxy_sel: self.default_proxy_sel,
            ..Dialog::blank()
        });
    }

    fn cmd_newline(&mut self) {
        if !self.cmd.newline() {
            self.set_toast(format!(
                "⚠ 命令窗口最多 {} 行",
                crate::multiline::MULTI_MAX_LINES
            ));
        }
    }

    pub(crate) fn cmd_confirm(&mut self) {
        let lines = self.cmd.trim_lines();
        let Some(input) = lines.first().cloned() else {
            self.close_cmd_window();
            return;
        };
        if lines.len() > 1 {
            self.set_toast(format!(
                "⚠ 仅处理第一行输入，其余 {} 行已忽略",
                lines.len() - 1
            ));
        }
        self.close_cmd_window();
        if input.starts_with("http://") || input.starts_with("https://") {
            self.open_add_dialog_with(&input);
        } else if torrent_path_like(&input) {
            match std::fs::read(crate::model::config::expand_tilde(&input)) {
                Ok(bytes) => match crate::bt::metainfo::TorrentMeta::parse(&bytes) {
                    Ok(meta) => self.open_add_bt_dialog_with(&input, &meta),
                    Err(_) => self.open_error_window("无法读取种子文件"),
                },
                Err(_) => self.open_error_window("无法读取种子文件"),
            }
        } else if crate::bt::magnet::is_bare_40hex(&input) {
            let prefill =
                crate::bt::magnet::bare_infohash_prefill(&input).unwrap_or_else(|| input.clone());
            match crate::bt::magnet::parse(&prefill) {
                crate::bt::magnet::MagnetParse::Valid(link) => self.open_magnet_meta(&link),
                crate::bt::magnet::MagnetParse::Invalid => {
                    self.open_error_window("无效的磁力链");
                }
            }
        } else if input.to_ascii_lowercase().starts_with("magnet:?") {
            match crate::bt::magnet::parse(&input) {
                crate::bt::magnet::MagnetParse::Valid(link) => self.open_magnet_meta(&link),
                crate::bt::magnet::MagnetParse::Invalid => {
                    self.open_error_window("无效的磁力链");
                }
            }
        } else {
            self.open_error_window("暂不支持该类型的链接");
        }
    }

    pub(crate) fn cmd_complete_path(&mut self) {
        let line = self.cmd.line().value.clone();
        let col = self.cmd.line().cursor;
        let before: String = line.chars().take(col).collect();
        let after: String = line.chars().skip(col).collect();

        let start = before
            .char_indices()
            .rev()
            .find(|&(_, c)| c.is_whitespace())
            .map(|(i, _)| i + 1)
            .unwrap_or(0);
        let token = &before[start..];
        if token.is_empty() {
            return;
        }
        if token.starts_with("http://") || token.starts_with("https://") {
            // URL 不是文件路径，补全不响应（2026-11-17 操作者裁决②）：
            // 输入保持原样、不弹任何提示；判定与 Enter 确认分流的 URL 臂同源。
            return;
        }
        let path_like = token.starts_with('/')
            || token.starts_with("./")
            || token.starts_with("../")
            || token.starts_with('~')
            || token.contains('/');
        if !path_like {
            return;
        }

        let (tok_dir, prefix) = match token.rsplit_once('/') {
            Some((d, p)) => (format!("{d}/"), p.to_string()),
            None => (String::new(), token.to_string()),
        };

        let expanded = if let Some(rest) = token.strip_prefix('~') {
            let home = crate::model::config::home_dir()
                .unwrap_or_else(|| std::path::PathBuf::from("/"))
                .to_string_lossy()
                .into_owned();
            format!("{home}{rest}")
        } else {
            token.to_string()
        };
        let scan_dir = match expanded.rsplit_once('/') {
            Some(("", _)) => "/".to_string(),
            Some((d, _)) => d.to_string(),
            None => ".".to_string(),
        };

        let show_hidden = prefix.starts_with('.');
        let mut cands: Vec<(String, bool)> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&scan_dir) {
            for entry in rd.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if !show_hidden && name.starts_with('.') {
                    continue;
                }
                if name.starts_with(prefix.as_str()) {
                    let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
                    cands.push((name, is_dir));
                }
            }
        }
        cands.sort_by(|a, b| a.0.cmp(&b.0));
        if cands.is_empty() {
            self.set_toast(format!("无匹配：{token}"));
            return;
        }

        let lcp = cands
            .iter()
            .skip(1)
            .fold(cands[0].0.clone(), |acc, (n, _)| {
                let mut l = 0usize;
                for (a, b) in acc.chars().zip(n.chars()) {
                    if a == b {
                        l += 1;
                    } else {
                        break;
                    }
                }
                acc.chars().take(l).collect()
            });

        let mut file_part = lcp;
        let unique = cands.len() == 1;
        if unique && cands[0].1 {
            file_part.push('/');
        }

        let new_before = format!(
            "{before_left}{tok_dir}{file_part}",
            before_left = &before[..start]
        );
        let new_line = format!("{new_before}{after}");

        let cur = self.cmd.row;
        self.cmd.lines[cur].set(new_line);
        self.cmd.lines[cur].set_cursor(new_before.chars().count());
        self.cmd.follow = true;

        if unique {
            if cands[0].1 {
                self.set_toast(format!("补全目录：{tok_dir}{file_part}"));
            }
        } else {
            let names: Vec<String> = cands.iter().take(5).map(|(n, _)| n.clone()).collect();
            let more = cands.len() - names.len();
            let suffix = if more > 0 {
                format!(" 等 {} 项", cands.len())
            } else {
                String::new()
            };
            self.set_toast(format!("{}{}", names.join("  "), suffix));
        }
    }

    pub(crate) fn cmd_paste(&mut self, text: &str) {
        self.cmd.insert_str(text);
    }

    pub(crate) fn on_cmd_key(&mut self, code: KeyCode, mods: KeyModifiers) {
        self.cmd.follow = true;
        if mods.contains(KeyModifiers::CONTROL) && code == KeyCode::Char('c') {
            self.quit = true;
            return;
        }
        if mods.contains(KeyModifiers::CONTROL)
            && (code == KeyCode::Char('j') || code == KeyCode::Enter)
        {
            self.cmd_confirm();
            return;
        }
        match code {
            KeyCode::Esc => self.close_cmd_window(),
            KeyCode::Char('q') | KeyCode::Char('Q') if self.cmd_focus != 0 => {
                self.close_cmd_window();
            }
            KeyCode::Enter if mods.contains(KeyModifiers::SHIFT) => self.cmd_newline(),
            KeyCode::Enter if mods.contains(KeyModifiers::ALT) => self.cmd_newline(),
            KeyCode::Enter => self.cmd_confirm(),
            KeyCode::Tab => {
                self.cmd_focus = (self.cmd_focus + 1) % 2;
                if self.cmd_focus == 0 {
                    self.cmd.line_mut().cursor_end();
                }
            }
            KeyCode::BackTab => {
                if self.cmd_focus != 0 {
                    self.cmd_focus = 0;
                } else {
                    self.cmd_complete_path();
                }
            }
            KeyCode::Left => self.cmd.left(),
            KeyCode::Right => self.cmd.right(),
            KeyCode::Up => self.cmd.up(),
            KeyCode::Down => self.cmd.down(),
            KeyCode::Home => self.cmd.to_first(),
            KeyCode::End => self.cmd.to_last(),
            KeyCode::Backspace => self.cmd.backspace(),
            KeyCode::Delete => self.cmd.delete(),
            KeyCode::Char(c) if self.cmd_focus == 0 && !c.is_control() => {
                self.cmd.insert_char(c);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod cmd_confirm_tests {

    use sha1::{Digest, Sha1};

    use super::*;
    use crate::bt::metainfo::TorrentMeta;

    fn make_app(tag: &str) -> App {
        crate::app::testutil::make_app_in("ezr-cmd", tag)
    }

    fn write_mini_torrent(dir: &std::path::Path, name: &str) -> String {
        let data = b"0123456789";
        let mut pieces = Vec::new();
        for chunk in data.chunks(4) {
            let mut h = Sha1::new();
            h.update(chunk);
            pieces.extend_from_slice(&h.finalize());
        }
        let mut out = Vec::new();
        out.extend_from_slice(b"d8:announce4:urls");
        out.extend_from_slice(
            format!(
                "4:infod6:lengthi10e4:name4:{}12:piece lengthi4e6:pieces{}:",
                &name[..4.min(name.len())],
                pieces.len()
            )
            .as_bytes(),
        );
        out.extend_from_slice(&pieces);
        out.push(b'e');
        out.push(b'e');
        let path = dir.join(name);
        std::fs::write(&path, &out).unwrap();
        path.to_string_lossy().to_string()
    }

    #[tokio::test]
    async fn confirm_empty_closes_without_action() {
        let mut app = make_app("empty");
        app.open_cmd_window();
        app.cmd_confirm();
        assert!(!app.cmd_open, "空输入仅关窗");
        assert!(app.dialog.is_none() && !app.err_open, "无任何浮层动作");
        app.shutdown().await;
    }

    #[tokio::test]
    async fn confirm_http_prefills_add_dialog() {
        let mut app = make_app("http");
        app.open_cmd_window();
        app.cmd.set_text("https://example.com/f.bin");
        app.cmd_confirm();
        assert!(!app.cmd_open, "先关命令窗口（D44）");
        assert!(!app.err_open);
        let d = app.dialog.as_ref().expect("HTTP 分流开添加对话框");
        assert_eq!(d.kind, DialogKind::Add);
        assert_eq!(d.url.value, "https://example.com/f.bin");
        app.shutdown().await;
    }

    #[tokio::test]
    async fn confirm_torrent_parses_and_opens_bt_dialog() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-cmd-bt");
        let path = write_mini_torrent(&dir, "ok.torrent");
        let mut app = make_app("bt");
        app.open_cmd_window();
        app.cmd.set_text(&path);
        app.cmd_confirm();
        assert!(!app.cmd_open && !app.err_open, "解析成功不开错误窗口");
        let d = app.dialog.as_ref().expect("开 BT 对话框");
        assert_eq!(d.kind, DialogKind::AddBt);
        assert_eq!(d.torrent.value, path);
        assert!(!d.bt_tree.is_empty(), "元数据文件树已预填");
        let (sel, total) = d.bt_counts();
        assert_eq!((sel, total), (1, 1));
        assert_eq!(d.task_name, "ok.t", "task_name = info.name（D50）");
        assert_eq!(
            d.conns.value, "64",
            "BT 并发预填（D48 口径默认 = bt_concurrency）"
        );
        assert_eq!(
            d.dir.value,
            crate::model::config::default_download_dir(),
            "保存到预填配置默认目录（D48，非 demo /srv/downloads）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_tilde_torrent_path_expands_home() {
        let Some(dir) = crate::app::testutil::uniq_home_dir("tilde") else {
            return;
        };
        let path = write_mini_torrent(&dir, "ok.torrent");
        assert!(std::path::Path::new(&path).is_file());
        let dirname = dir.file_name().unwrap().to_string_lossy().to_string();
        let input = format!("~/{dirname}/ok.torrent");
        let mut app = make_app("tilde");
        app.open_cmd_window();
        app.cmd.set_text(&input);
        app.cmd_confirm();
        assert!(!app.cmd_open && !app.err_open, "~/ 路径展开后可读取并解析");
        let d = app.dialog.as_ref().expect("~/ 种子路径开 BT 对话框");
        assert_eq!(d.kind, DialogKind::AddBt);
        assert_eq!(d.torrent.value, input, "对话框回显输入原文");
        assert!(!d.bt_tree.is_empty(), "元数据文件树已预填");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_broken_torrent_opens_error_window() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-cmd-bad");
        let path = dir.join("bad.torrent");
        std::fs::write(&path, b"garbage-not-bencode").unwrap();
        let mut app = make_app("bad");
        app.open_cmd_window();
        app.cmd.set_text(path.to_string_lossy().as_ref());
        app.cmd_confirm();
        assert!(app.dialog.is_none(), "解析失败不再打开 BT 对话框（D55）");
        assert!(app.err_open, "开错误窗口（D56）");
        assert_eq!(app.err_msg, "无法读取种子文件");
        app.close_error_window();
        assert!(!app.err_open && app.err_msg.is_empty(), "位置关闭即清");
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_other_inputs_open_unsupported_error() {
        let mut app = make_app("other");
        for input in ["ftp://example.com/f.bin", "随便写点什么", "plain.torrent"] {
            app.open_cmd_window();
            app.cmd.set_text(input);
            app.cmd_confirm();
            assert!(app.err_open, "{input} → 错误窗口");
            assert_eq!(app.err_msg, "暂不支持该类型的链接", "D53 钦定文案");
            assert!(app.dialog.is_none());
            app.close_error_window();
        }
        app.shutdown().await;
    }

    #[tokio::test]
    async fn confirm_magnet_invalid_arm_and_prefill() {
        let mut app = make_app("other");
        app.open_cmd_window();
        app.cmd.set_text("magnet:?xt=urn:btih:deadbeef");
        app.cmd_confirm();
        assert!(app.err_open, "非法磁力 → 错误窗口（D56 第四臂）");
        assert_eq!(app.err_msg, "无效的磁力链");
        assert!(!app.meta_open, "错误臂不开元数据窗口");
        app.close_error_window();

        app.open_cmd_window();
        app.cmd
            .set_text("magnet:?xt=urn:btih:08ada5a7a6183aae1e09d831df6748d566095a10&dn=x");
        app.cmd_confirm();
        assert!(app.meta_open, "合法磁力 → 元数据窗口（磁力臂）");
        assert_eq!(
            app.meta_magnet,
            "magnet:?xt=urn:btih:08ada5a7a6183aae1e09d831df6748d566095a10&dn=x"
        );
        app.close_magnet_meta();

        app.open_cmd_window();
        app.cmd.set_text("08ADA5A7A6183AAE1E09D831DF6748D566095A10");
        app.cmd_confirm();
        assert!(app.meta_open, "裸 40hex → 补头臂");
        assert_eq!(
            app.meta_magnet,
            "magnet:?xt=urn:btih:08ADA5A7A6183AAE1E09D831DF6748D566095A10"
        );
        app.close_magnet_meta();
        app.shutdown().await;
    }

    #[tokio::test]
    async fn confirm_multiline_takes_first_and_toasts_rest() {
        let mut app = make_app("multi");
        app.open_cmd_window();
        app.cmd.set_text("magnet:?x=1\nhttp://example.com/a.bin");
        app.cmd_confirm();
        assert!(app.err_open, "第一行非法磁力 → 错误窗口（D56 第四臂）");
        assert_eq!(app.err_msg, "无效的磁力链");
        app.close_error_window();
        assert_eq!(
            app.toast.as_deref(),
            Some("⚠ 仅处理第一行输入，其余 1 行已忽略"),
            "多行忽略提示（错误窗口文案承载在 err_msg，不占 toast 槽位）"
        );
        app.shutdown().await;
    }

    #[test]
    fn torrent_path_like_predicate() {
        assert!(torrent_path_like("/srv/t/a.torrent"));
        assert!(torrent_path_like("./a.torrent"));
        assert!(torrent_path_like("../a.torrent"));
        assert!(torrent_path_like("~/a.torrent"));
        assert!(torrent_path_like("dir/a.torrent"));
        assert!(!torrent_path_like("plain.torrent"));
        assert!(!torrent_path_like("/srv/t/a.zip"));
        assert!(!torrent_path_like("magnet:?xt=urn:btih:x"));
    }

    #[test]
    fn parse_rejects_garbage_meta_path() {
        assert!(TorrentMeta::parse(b"garbage").is_err());
    }

    // ---- cmd_complete_path 补全覆盖（QA 终验轮：comp 24 × bin 套件 0 覆盖，
    //      CRAP 600 全仓最差；补测不涉行为变更）----

    #[tokio::test]
    async fn complete_unique_dir_appends_slash_and_toasts() {
        let mut app = make_app("complete-dir");
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-cmpl-dir");
        std::fs::create_dir_all(dir.join("alphadir")).unwrap();
        let token = format!("{}/alphadir", dir.to_string_lossy());
        app.open_cmd_window();
        app.cmd.set_text(&token);
        app.cmd.line_mut().cursor_end();
        app.cmd_complete_path();
        assert_eq!(
            app.cmd.line().value,
            format!("{token}/"),
            "唯一目录候选应补全为目录并追加 /"
        );
        assert_eq!(
            app.toast.as_deref(),
            Some(format!("补全目录：{token}/").as_str()),
            "唯一目录补全应报补全目录 toast"
        );
        app.shutdown().await;
    }

    #[tokio::test]
    async fn complete_multi_candidate_extends_lcp_and_lists() {
        let mut app = make_app("complete-multi");
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-cmpl-multi");
        std::fs::write(dir.join("alpha.txt"), b"x").unwrap();
        std::fs::write(dir.join("alpha2.txt"), b"x").unwrap();
        std::fs::create_dir_all(dir.join("alphadir")).unwrap();
        let token = format!("{}/alpha", dir.to_string_lossy());
        app.open_cmd_window();
        app.cmd.set_text(&token);
        app.cmd.line_mut().cursor_end();
        app.cmd_complete_path();
        assert!(
            app.cmd.line().value.ends_with("/alpha"),
            "多候选应补全到公共前缀 lcp：{:?}",
            app.cmd.line().value
        );
        let toast = app.toast.as_deref().unwrap_or("");
        assert!(
            toast.contains("alpha.txt"),
            "候选列表应含 alpha.txt: {toast}"
        );
        assert!(toast.contains("alphadir"), "候选列表应含 alphadir: {toast}");
        app.shutdown().await;
    }

    #[tokio::test]
    async fn complete_no_match_toasts_without_change() {
        let mut app = make_app("complete-none");
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-cmpl-none");
        let token = format!("{}/zzz", dir.to_string_lossy());
        app.open_cmd_window();
        app.cmd.set_text(&token);
        app.cmd.line_mut().cursor_end();
        app.cmd_complete_path();
        assert_eq!(app.cmd.line().value, token, "无匹配不应改动输入行");
        assert!(
            app.toast.as_deref().unwrap_or("").starts_with("无匹配："),
            "无匹配应报无匹配 toast：{:?}",
            app.toast
        );
        app.shutdown().await;
    }

    #[tokio::test]
    async fn complete_url_token_unresponded() {
        let mut app = make_app("complete-url");
        let token = "https://example.com/ann";
        app.open_cmd_window();
        app.cmd.set_text(token);
        app.cmd_complete_path();
        assert_eq!(
            app.cmd.line().value,
            token,
            "URL 不是文件路径，补全应完全不响应（输入保持原样）"
        );
        let toast = app.toast.as_deref().unwrap_or("");
        assert!(
            !toast.starts_with("补全目录：") && !toast.starts_with("无匹配："),
            "URL token 不应弹任何补全提示：{toast:?}"
        );
        app.shutdown().await;
    }

    #[tokio::test]
    async fn cmd_key_ctrl_c_quit_esc_close_tab_focus() {
        let mut app = make_app("key1");
        app.open_cmd_window();
        app.on_cmd_key(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert!(app.quit, "Ctrl+C 置退出");
        app.quit = false;
        app.open_cmd_window();
        app.on_cmd_key(KeyCode::Esc, KeyModifiers::NONE);
        assert!(!app.cmd_open, "Esc 关窗");
        app.on_cmd_key(KeyCode::Tab, KeyModifiers::NONE);
        assert_eq!(app.cmd_focus, 1, "Tab 切焦点");
        app.on_cmd_key(KeyCode::BackTab, KeyModifiers::NONE);
        assert_eq!(app.cmd_focus, 0, "BackTab 回焦点");
        app.shutdown().await;
    }
}
