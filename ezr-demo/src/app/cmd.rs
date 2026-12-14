use crossterm::event::{KeyCode, KeyModifiers};

use super::*;

pub(crate) fn torrent_path_like(token: &str) -> bool {
    token.ends_with(".torrent")
        && (token.starts_with('/')
            || token.starts_with("./")
            || token.starts_with("../")
            || token.starts_with("~")
            || token.contains('/'))
}

fn expand_tilde(token: &str) -> String {
    match token.strip_prefix('~') {
        Some(rest) => {
            let home = std::env::var("HOME").unwrap_or_else(|_| "/".to_string());
            format!("{home}{rest}")
        }
        None => token.to_string(),
    }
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

    fn cmd_newline(&mut self) {
        if !self.cmd.newline() {
            self.set_toast(format!(
                "⚠ 命令窗口最多 {} 行",
                crate::multiline::MULTI_MAX_LINES
            ));
        }
    }

    pub(super) fn cmd_confirm(&mut self) {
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
            if std::path::Path::new(&expand_tilde(&input)).is_file() {
                self.open_add_bt_dialog_with(&input);
            } else {
                self.open_error_window("无法读取种子文件");
            }
        } else {
            match route_magnet(&input) {
                Some((MagnetRoute::Meta, info)) => self.start_meta_session(info),
                Some((MagnetRoute::Invalid, _)) => self.open_error_window("无效的磁力链"),
                None => self.open_error_window("暂不支持该类型的链接"),
            }
        }
    }

    pub(super) fn cmd_complete_path(&mut self) {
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
            let home = std::env::var("HOME").unwrap_or_else(|_| "/".to_string());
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

    pub(super) fn cmd_paste(&mut self, text: &str) {
        self.cmd.insert_str(text);
    }

    pub(super) fn on_cmd_key(&mut self, code: KeyCode, mods: KeyModifiers) {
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
mod cmd_route_tests {
    use super::*;

    fn confirm_input(input: &str) -> App {
        let mut app = App::new();
        app.open_cmd_window();
        app.cmd.line_mut().set(input.to_string());
        app.cmd_confirm();
        app
    }

    #[test]
    fn torrent_path_like_predicate_matches_product() {
        assert!(torrent_path_like("/srv/t/a.torrent"));
        assert!(torrent_path_like("./a.torrent"));
        assert!(torrent_path_like("../a.torrent"));
        assert!(torrent_path_like("~/a.torrent"));
        assert!(torrent_path_like("dir/a.torrent"));
        assert!(!torrent_path_like("plain.torrent"));
        assert!(!torrent_path_like("/srv/t/a.zip"));
    }

    #[test]
    fn http_url_routes_to_add_dialog() {
        let app = confirm_input("https://example.com/a.bin");
        assert!(app.dialog.is_some(), "http(s) → 添加任务：HTTP(S)");
        assert!(!app.err_open, "无错误窗口");
    }

    #[test]
    fn magnet_link_routes_to_metadata_window() {
        let app = confirm_input(
            "magnet:?xt=urn:btih:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b&dn=x&tr=http%3A%2F%2Ft.example%2Fa",
        );
        assert!(app.meta_open, "磁力臂 → 「获取元数据」窗口（FR-03-01①）");
        assert!(!app.err_open, "无错误窗口");
        assert!(app.dialog.is_none(), "不开 BT 对话框");
        assert_eq!(app.meta_btih, "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b");
        assert_eq!(
            app.meta_trackers,
            vec!["http://t.example/a"],
            "tr= 解码预填"
        );
        assert_eq!(
            app.meta_magnet,
            "magnet:?xt=urn:btih:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b&dn=x&tr=http%3A%2F%2Ft.example%2Fa",
            "磁力行预填 = magnet 原文（所见即所输）"
        );
        assert!(!app.cmd_open, "命令窗口先关闭");
    }

    #[test]
    fn bare_infohash_routes_with_prepended_magnet_header() {
        let app = confirm_input("9F86D081884C7D659A2FEAA0C55AD015A3BF4F1B");
        assert!(app.meta_open, "裸 40hex 补头臂（D121②）");
        assert_eq!(
            app.meta_magnet, "magnet:?xt=urn:btih:9F86D081884C7D659A2FEAA0C55AD015A3BF4F1B",
            "补头后完整 magnet，原文大小写保留"
        );
        assert_eq!(app.meta_btih, "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b");
    }

    #[test]
    fn invalid_magnet_rejected_to_error_window() {
        for bad in [
            "magnet:?dn=x",
            "magnet:?xt=urn:sha1:0123456789012345678901234567890123456789",
            "magnet:?xt=urn:btih:zzzz",
        ] {
            let app = confirm_input(bad);
            assert!(app.err_open, "非法磁力第四臂: {bad}");
            assert_eq!(app.err_msg, "无效的磁力链", "D121⑤ 钦定文案");
            assert!(!app.meta_open, "错误臂不开元数据窗口");
        }
    }

    #[test]
    fn duplicate_magnet_rejected_by_btih_and_session_domain() {
        let btih = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b";
        let magnet = format!("magnet:?xt=urn:btih:{btih}");

        let mut app = App::new();
        app.open_cmd_window();
        app.cmd.line_mut().set(magnet.clone());
        app.cmd_confirm();
        assert!(app.meta_open, "首次输入开元数据会话");

        app.open_cmd_window();
        app.cmd
            .line_mut()
            .set(format!("magnet:?xt=urn:btih:{}&dn=y", btih.to_uppercase()));
        app.cmd_confirm();
        assert_eq!(
            app.err_msg, "该链接的任务已存在",
            "会话域 + btih 小写归一判重（D134①/D121⑥）"
        );
        assert!(
            app.meta_open,
            "判重不终止进行中会话（错误窗为唯一拦截载体）"
        );

        app.close_error_window();
        app.close_meta_window();
        app.open_cmd_window();
        app.cmd.line_mut().set(magnet.clone());
        app.cmd_confirm();
        assert!(
            app.meta_open,
            "会话已终止后同 btih 重新进入 → 新会话（D124① 不持久化）"
        );
        assert!(!app.err_open, "重新进入非判重，不弹错误窗");
    }

    #[test]
    fn duplicate_magnet_task_rejected_by_registered_btih() {
        let btih = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b";
        let magnet = format!("magnet:?xt=urn:btih:{btih}");
        let mut app = App::new();
        app.open_cmd_window();
        app.cmd.line_mut().set(magnet.clone());
        app.cmd_confirm();
        app.meta_ready_transition();
        app.dlg_confirm_add_bt(false);
        assert_eq!(app.tasks.last().unwrap().url, magnet, "磁力任务入库");

        app.open_cmd_window();
        app.cmd.line_mut().set(magnet);
        app.cmd_confirm();
        assert_eq!(app.err_msg, "该链接的任务已存在", "任务域 btih 判重");
        assert!(!app.meta_open);
    }

    #[test]
    fn metadata_session_ready_transitions_to_bt_dialog() {
        let mut app = confirm_input(
            "magnet:?xt=urn:btih:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b&tr=http%3A%2F%2Ft.example%2Fa",
        );
        assert!(app.meta_open);
        app.meta_ready_transition();
        assert!(!app.meta_open, "就绪后元数据窗口关闭");
        let d = app.dialog.as_ref().expect("就绪转「添加任务：BT」");
        assert_eq!(d.kind, DialogKind::AddBt);
        assert!(
            d.torrent_lock,
            "url 行只读编辑锁（D122①；操作者 bug 轮首行字段改名 url）"
        );
        assert_eq!(
            d.torrent.value,
            "magnet:?xt=urn:btih:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b&tr=http%3A%2F%2Ft.example%2Fa"
        );
        assert_eq!(
            d.trackers.text(),
            "http://t.example/a",
            "trackers 预填 = tr= 逐行"
        );
        assert!(!d.bt_tree.is_empty(), "文件树 = 演示元数据树");
    }

    #[test]
    fn locked_seed_row_ignores_edits() {
        let mut app = confirm_input("magnet:?xt=urn:btih:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b");
        app.meta_ready_transition();
        app.on_dialog_key(KeyCode::Tab, KeyModifiers::empty());
        app.on_dialog_key(KeyCode::BackTab, KeyModifiers::empty());
        app.on_dialog_key(KeyCode::Char('X'), KeyModifiers::empty());
        app.on_dialog_key(KeyCode::Backspace, KeyModifiers::empty());
        assert_eq!(
            app.dialog.as_ref().unwrap().torrent.value,
            "magnet:?xt=urn:btih:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b",
            "只读锁：字符/退格不改写 url 行"
        );
    }

    #[test]
    fn closing_metadata_window_terminates_session() {
        let mut app = confirm_input("magnet:?xt=urn:btih:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b");
        app.on_key(KeyCode::Esc, KeyModifiers::empty());
        assert!(!app.meta_open, "Esc = 终止演示流程");
        assert!(app.tasks.len() == 15, "不建任务（FR-03-14④）");
        assert!(app.dialog.is_none());
    }

    #[test]
    fn missing_torrent_file_rejected_to_error_window() {
        let app = confirm_input("/nonexistent-ezr-demo/x.torrent");
        assert!(app.err_open, "种子不可读 → 错误窗口（产品同构）");
        assert_eq!(app.err_msg, "无法读取种子文件");
        assert!(app.dialog.is_none());
    }

    #[test]
    fn existing_torrent_file_routes_to_bt_dialog() {
        let dir = std::env::temp_dir().join("ezr-demo-cmd-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ezr-route-check.torrent");
        std::fs::write(&path, b"d4:infod6:lengthi1eee").unwrap();
        let app = confirm_input(&path.to_string_lossy());
        std::fs::remove_file(&path).ok();
        assert!(app.dialog.is_some(), "存在的 .torrent 路径 → 添加任务：BT");
        assert!(!app.err_open);
        assert_eq!(
            app.dialog.as_ref().unwrap().torrent.value,
            path.to_string_lossy(),
            "BT 对话框 url 行预填输入路径"
        );
    }
}
