use super::{App, Dialog, DialogKind, CHECKSUM_ALGOS};
use crate::engine::Cmd;
use crate::model::checksum::CK_NONE;
use crate::model::namegen::{DOWNLOADING_EXT, SIDECAR_EXT};
use crate::model::sidecar::Sidecar;
use crate::model::{
    checksum, is_http_url, namegen, protocol_of_url, unix_now, Checksum, Task, TaskState,
};
use crate::multiline::MultiLineBuf;
use crate::textfield::TextInput;

pub(crate) fn cookies_buf(text: &str) -> MultiLineBuf {
    let mut b = MultiLineBuf::new();
    if !text.is_empty() {
        b.set_text(text);
    }
    b
}

pub(crate) fn normalize_cookies(text: &str) -> String {
    text.split('\n')
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("; ")
}

fn validate_add_url(url: &str) -> Result<(), String> {
    if url.is_empty() {
        return Err("⚠ 请输入下载 URL".to_string());
    }
    if !is_http_url(url) {
        return Err("⚠ 仅支持 http:// 或 https:// 链接".to_string());
    }
    Ok(())
}

fn conns_from_input(raw: &str, fallback: usize) -> usize {
    match raw.parse::<usize>() {
        Ok(v) if (1..=128).contains(&v) => v,
        _ => fallback,
    }
}

#[must_use]
pub fn parse_speed_raw(raw: &str) -> Option<(f64, &str, String)> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let split = s
        .char_indices()
        .find(|(_, c)| !(c.is_ascii_digit() || *c == '.'))
        .map(|(i, _)| i)
        .unwrap_or(s.len());
    let (num, unit) = s.split_at(split);
    if num.is_empty() || num.matches('.').count() > 1 {
        return None;
    }
    let n: f64 = num.parse().ok()?;
    if !n.is_finite() || n < 0.0 {
        return None;
    }
    let unit = unit.trim().trim_end_matches("/s").trim().to_lowercase();
    Some((n, num, unit))
}

#[must_use]
pub fn parse_speed_limit(raw: &str) -> Option<u64> {
    let (n, _, unit) = parse_speed_raw(raw)?;
    let mult = super::dialog_keys::speed_unit_mult(&unit)?;
    let v = n * mult;
    if v >= u64::MAX as f64 {
        return Some(u64::MAX);
    }
    Some(v.round() as u64)
}

pub fn fmt_speed_limit(v: u64) -> String {
    if v == 0 {
        return "0".to_string();
    }
    if v.is_multiple_of(1_073_741_824) {
        return format!("{} GiB/s", v / 1_073_741_824);
    }
    if v.is_multiple_of(1_048_576) {
        return format!("{} MiB/s", v / 1_048_576);
    }
    if v.is_multiple_of(1024) {
        return format!("{} KiB/s", v / 1024);
    }
    format!("{} B/s", v)
}

impl App {
    pub(super) fn proxy_selection_for(&mut self, proxy: &crate::model::ProxyChoice) -> usize {
        match self.proxy_options.iter().position(|o| o == proxy) {
            Some(i) => i,
            None => {
                self.proxy_options.push(proxy.clone());
                if let crate::model::ProxyChoice::Named(n) = proxy {
                    self.proxy_labels.push(n.clone());
                }
                self.proxy_options.len() - 1
            }
        }
    }
    pub(crate) fn set_dialog(&mut self, d: Dialog) {
        self.dialog = Some(d);
        self.dlg_pos = None;
        self.dlg_drag = None;
        self.dlg_area = None;
    }

    /// 添加确认链的保存目录解析：空输入回退配置/默认目录，再归一化。
    /// 判重（bug27：任务按 URL 唯一，与保存目录无关）与任务构造共用本口径。
    pub(super) fn resolve_confirm_dir(&self, dir_raw: &str) -> String {
        let dir = if dir_raw.is_empty() {
            self.cfg
                .download_dir
                .clone()
                .unwrap_or_else(crate::model::config::default_download_dir)
        } else {
            dir_raw.to_string()
        };
        crate::model::config::normalize_save_dir(&dir)
    }

    pub(super) fn url_task_exists(&self, url: &str) -> bool {
        self.tasks.iter().any(|t| t.url == url)
    }
    pub(super) fn derive_add_task_name(&self, url: &str, dir: &str) -> (String, bool) {
        let base_name = namegen::derive_name(None, None, url);
        let occupied = self
            .tasks
            .iter()
            .any(|t| t.save_dir == dir && t.name == base_name && t.state != TaskState::Completed);
        let resumed =
            !occupied && Sidecar::load(&format!("{dir}/{base_name}{SIDECAR_EXT}")).is_some();
        let name = if resumed {
            base_name.clone()
        } else {
            let tasks = &self.tasks;
            namegen::dedupe(&base_name, |n| {
                tasks.iter().any(|t| t.name == n && t.save_dir == dir)
                    || namegen::exists_on_disk(dir, n)
            })
        };
        (name, resumed)
    }

    pub(super) fn register_new_task(&mut self, t: Task) {
        self.tasks.push(t);
        self.dialog = None;
        self.set_filter(0);
        let flen = self.filtered().len();
        if flen > 0 {
            self.selected = flen - 1;
        }
    }

    fn announce_add_task(&mut self, paused: bool, resumed: bool, id: u32, name: &str) {
        if paused {
            if resumed {
                self.set_toast(format!(
                    "⏸ 已添加任务 #{id}: {name}（发现有效断点，已暂停，按空格继续）"
                ));
            } else {
                self.set_toast(format!(
                    "⏸ 已添加任务 #{id}: {name}（已暂停，按空格开始下载）"
                ));
            }
        } else if resumed {
            self.set_toast(format!(
                "✓ 已添加任务 #{id}: {name}（发现有效断点，将自动接续）"
            ));
        } else {
            self.set_toast(format!("✓ 已添加任务 #{id}: {name}"));
        }
    }

    fn checksum_from_input(
        &mut self,
        ck_type: usize,
        ck_raw: &str,
        ck_focus: usize,
    ) -> Option<Option<Checksum>> {
        let entries = checksum::checksum_dropdown();
        let (algo, need) = entries[ck_type.min(entries.len() - 1)];
        if ck_type == CK_NONE {
            return Some(None);
        }
        if ck_raw.is_empty() {
            self.set_toast(format!("⚠ {algo} 校验码不可为空（需 {need} 位十六进制）"));
            if let Some(d) = self.dialog.as_mut() {
                d.focus_field(ck_focus);
            }
            return None;
        }
        let algo_idx = ck_type - 1;
        match checksum::validate_value(algo_idx, ck_raw) {
            Ok(v) => Some(Some(Checksum {
                algo: CHECKSUM_ALGOS[algo_idx].0,
                value: v,
            })),
            Err(e) => {
                let algo = CHECKSUM_ALGOS[algo_idx].0;
                self.set_toast(format!("⚠ {algo} {e}"));
                if let Some(d) = self.dialog.as_mut() {
                    d.focus_field(ck_focus);
                }
                None
            }
        }
    }

    pub(super) fn dlg_activate_add(&mut self, btn: usize) {
        match btn {
            8 => self.dlg_confirm_add(),
            9 => self.dlg_add_only(),
            10 => self.dialog = None,
            _ => {}
        }
    }

    pub(super) fn dlg_activate_modify(&mut self, btn: usize) {
        match btn {
            6 => self.dlg_confirm_modify(),
            7 => self.dialog = None,
            _ => {}
        }
    }

    pub(super) fn dialog_task_idx(&mut self) -> Option<usize> {
        let id = self.dialog.as_ref()?.task_id?;
        let Some(idx) = self.tasks.iter().position(|t| t.id == id) else {
            self.dialog = None;
            return None;
        };
        Some(idx)
    }

    pub(super) fn prefill_dialog(&self, conns: usize) -> Dialog {
        Dialog {
            conns: TextInput::with_value(conns.to_string()),
            down_limit: TextInput::with_value(fmt_speed_limit(self.cfg.task_max_download_speed)),
            up_limit: TextInput::with_value(fmt_speed_limit(self.cfg.task_max_upload_speed)),
            down_prefill: self.cfg.task_max_download_speed,
            up_prefill: self.cfg.task_max_upload_speed,
            proxy_sel: self.default_proxy_sel,
            ..Dialog::blank()
        }
    }

    pub(super) fn dlg_confirm_modify(&mut self) {
        let Some(idx) = self.dialog_task_idx() else {
            return;
        };
        let Some(d) = self.dialog.as_ref() else {
            return;
        };
        let Some(id) = d.task_id else {
            return;
        };
        let conns_raw = d.conns.value.trim().to_string();
        let down_raw = d.down_limit.value.trim().to_string();
        let ck_raw = d.ck_value.value.trim().to_string();
        let ck_type = d.ck_type;
        let cookies_val = normalize_cookies(&d.cookies.text());
        let proxy_sel = d.proxy_sel.min(self.proxy_options.len().saturating_sub(1));
        let proxy = self.proxy_options[proxy_sel].clone();

        let concurrency = if conns_raw.is_empty() {
            self.tasks[idx].concurrency
        } else {
            conns_raw.parse::<usize>().unwrap_or(0).clamp(1, 128)
        };

        let cfg_down = self.cfg.task_max_download_speed;
        let new_down = if down_raw.is_empty() {
            cfg_down
        } else {
            match parse_speed_limit(&down_raw) {
                Some(v) => v,
                None => {
                    self.set_toast("⚠ 限速值非法（整数 B/s 或单位字符串，如 512 KiB/s）");
                    if let Some(d) = self.dialog.as_mut() {
                        d.focus_field(1);
                    }
                    return;
                }
            }
        };

        let Some(checksum) = self.checksum_from_input(ck_type, &ck_raw, 3) else {
            return;
        };

        let (endpoint, missing) = self.cfg.resolve_proxy(&proxy);
        if missing {
            if let crate::model::ProxyChoice::Named(name) = &proxy {
                self.set_toast(format!("⚠ 引用的代理「{name}」不存在，已按直连"));
            }
        }

        {
            let t = &mut self.tasks[idx];
            t.concurrency = concurrency;
            t.checksum = checksum;
            t.proxy = proxy;
            t.cookies = cookies_val;
            t.max_download_speed = new_down;
        }
        self.dialog = None;
        let engine = self.engine.clone();
        tokio::spawn(async move {
            engine
                .send(Cmd::Reconfigure {
                    id,
                    concurrency,
                    endpoint,
                    max_download_speed: new_down,
                })
                .await;
        });
        self.set_toast("✓ 任务参数已更新，立即生效");
        self.save_registry();
    }

    pub(super) fn dlg_confirm_add(&mut self) {
        self.dlg_finish_add(false);
    }

    pub(super) fn dlg_add_only(&mut self) {
        self.dlg_finish_add(true);
    }

    fn dlg_finish_add(&mut self, paused: bool) {
        let Some(d) = self.dialog.as_ref() else {
            return;
        };
        let url = d.url.value.trim().to_string();
        if let Err(msg) = validate_add_url(&url) {
            self.set_toast(msg);
            return;
        }
        let dir_raw = d.dir.value.trim().to_string();
        let conns_raw = d.conns.value.trim().to_string();
        let down_raw = d.down_limit.value.clone();
        let down_prefill = d.down_prefill;
        let ck_raw = d.ck_value.value.trim().to_string();
        let ck_type = d.ck_type;
        let cookies_val = normalize_cookies(&d.cookies.text());
        let proxy = self.proxy_options[d.proxy_sel.min(self.proxy_options.len() - 1)].clone();

        let Some(checksum) = self.checksum_from_input(ck_type, &ck_raw, 5) else {
            return;
        };

        let protocol = protocol_of_url(&url);
        let dir = self.resolve_confirm_dir(&dir_raw);
        if self.url_task_exists(&url) {
            self.open_error_window("该链接的任务已存在");
            return;
        }
        let id = self.alloc_task_id();
        let (name, resumed) = self.derive_add_task_name(&url, &dir);
        let conns = conns_from_input(&conns_raw, self.cfg.http_concurrency);
        let down_limit = parse_speed_limit(&down_raw).unwrap_or(down_prefill);
        let checksum = Self::resolve_checksum(&dir, &name, checksum);
        let ts = unix_now();
        let mut t = Task::new_queued(
            id,
            name.clone(),
            protocol,
            url.clone(),
            dir,
            conns,
            self.cfg.max_retries,
            checksum,
            proxy,
            ts,
        );
        if paused {
            t.state = TaskState::Paused;
        }
        if resumed {
            t.name_locked = true;
            t.resume_orphan = true;
        }
        t.max_download_speed = down_limit;
        t.cookies = cookies_val;
        self.register_new_task(t);
        self.announce_add_task(paused, resumed, id, &name);
        self.save_registry();
    }

    pub(super) fn dlg_activate_delete(&mut self, btn: usize) {
        let Some(idx) = self.sel_idx() else {
            self.dialog = None;
            return;
        };
        let (id, name) = {
            let t = &self.tasks[idx];
            (t.id, t.name.clone())
        };
        match btn {
            0 => {
                self.remove_task(idx, id, false);
                self.set_toast(format!("🗑 已删除任务（保留文件）: {name}"));
                self.dialog = None;
            }
            1 => {
                self.remove_task(idx, id, true);
                self.set_toast(format!("🗑 已删除任务，正在停止引擎并清理本地文件: {name}"));
                self.dialog = None;
            }
            _ => {
                self.dialog = None;
            }
        }
        let flen = self.filtered().len();
        if self.selected >= flen {
            self.selected = flen.saturating_sub(1);
        }
    }

    pub(super) fn remove_task(&mut self, idx: usize, id: u32, delete_files: bool) {
        let (save_dir, name) = {
            let t = &self.tasks[idx];
            (t.save_dir.clone(), t.name.clone())
        };
        self.tasks.remove(idx);
        self.pending_seed_resume.retain(|x| *x != id);
        self.clear_conn_stats(id);
        self.clear_bt_conn_stats(id);
        if delete_files {
            self.pending_deletes.insert(id, (save_dir, name));
        }
        let engine = self.engine.clone();
        tokio::spawn(async move {
            engine.send(Cmd::CancelBt { id }).await;
            engine.send(Cmd::Cancel { id }).await;
        });
        self.save_registry();
    }

    pub(super) fn delete_task_files(save_dir: &str, name: &str) {
        let base = save_dir.trim_end_matches('/');
        // 多文件 BT 任务的落盘形态是目录树（save_dir/name/…，bug28②）：
        // 目录按整树删除，单文件（HTTP/单文件 BT）按文件删除。
        let main_path = format!("{base}/{name}");
        let main = std::path::Path::new(&main_path);
        if main.is_dir() {
            let _ = std::fs::remove_dir_all(main);
        } else {
            let _ = std::fs::remove_file(main);
        }
        for path in [
            format!("{base}/{name}{DOWNLOADING_EXT}"),
            format!("{base}/{name}{SIDECAR_EXT}"),
        ] {
            let _ = std::fs::remove_file(&path);
        }
    }

    #[cfg(test)]
    pub fn open_add_dialog(&mut self) {
        self.set_dialog(Dialog {
            dir: TextInput::with_value(crate::model::config::default_save_dir_prefill(&self.cfg)),
            down_limit: TextInput::with_value(fmt_speed_limit(self.cfg.task_max_download_speed)),
            up_limit: TextInput::with_value(fmt_speed_limit(self.cfg.task_max_upload_speed)),
            down_prefill: self.cfg.task_max_download_speed,
            up_prefill: self.cfg.task_max_upload_speed,
            proxy_sel: self.default_proxy_sel,
            ..Dialog::blank()
        });
    }

    pub fn open_modify_dialog(&mut self) {
        let Some(t) = self.sel_task() else {
            self.set_toast("没有选中的任务");
            return;
        };
        if t.state == TaskState::Completed {
            self.set_toast("⚠ 已完成任务不可修改");
            return;
        }
        let (id, name, concurrency, checksum, proxy, cur_down, cur_up) = (
            t.id,
            t.name.clone(),
            t.concurrency,
            t.checksum.clone(),
            t.proxy.clone(),
            t.max_download_speed,
            t.max_upload_speed,
        );
        let cookies_src = t.cookies.clone();
        let ck_type = checksum
            .as_ref()
            .map(|c| checksum::algo_index_exact_or_default(c.algo) + 1)
            .unwrap_or(CK_NONE);
        let proxy_sel = self.proxy_selection_for(&proxy);
        self.set_dialog(Dialog {
            kind: DialogKind::Modify,
            conns: TextInput::with_value(concurrency.to_string()),
            down_limit: TextInput::with_value(fmt_speed_limit(cur_down)),
            up_limit: TextInput::with_value(fmt_speed_limit(cur_up)),
            down_prefill: cur_down,
            up_prefill: cur_up,
            ck_type,
            ck_value: TextInput::with_value(checksum.map(|c| c.value).unwrap_or_default()),
            ck_sel: ck_type,
            proxy_sel,
            task_name: name,
            task_id: Some(id),
            cookies: cookies_buf(&cookies_src),
            ..Dialog::blank()
        });
    }

    pub fn open_delete_dialog(&mut self) {
        let Some(t) = self.sel_task() else {
            self.set_toast("没有选中的任务");
            return;
        };
        self.set_dialog(Dialog {
            kind: DialogKind::Delete,
            task_name: t.name.clone(),
            ..Dialog::blank()
        });
    }
}

#[cfg(test)]
mod speed_limit_tests {
    use super::parse_speed_limit;

    #[test]
    fn parse_speed_limit_accepts_integer_and_binary_units() {
        assert_eq!(parse_speed_limit("0"), Some(0), "0 = 合法不限速");
        assert_eq!(parse_speed_limit("500000"), Some(500_000));
        assert_eq!(parse_speed_limit("512"), Some(512));
        assert_eq!(
            parse_speed_limit("512 KiB/s"),
            Some(524_288),
            "KiB = 1024（bug21 二进制口径）"
        );
        assert_eq!(parse_speed_limit("512k"), Some(524_288), "k 后缀");
        assert_eq!(parse_speed_limit("1 MiB/s"), Some(1_048_576));
        assert_eq!(parse_speed_limit("1m"), Some(1_048_576));
        assert_eq!(
            parse_speed_limit("2 MB/s"),
            Some(2_097_152),
            "MB 同 MiB 二进制"
        );
        assert_eq!(parse_speed_limit("500KB/s"), Some(512_000));
        assert_eq!(
            parse_speed_limit(" 2 mib/s "),
            Some(2_097_152),
            "大小写与空白"
        );
        assert_eq!(parse_speed_limit("1.5 KiB/s"), Some(1536));
        assert_eq!(parse_speed_limit("2 MiB"), Some(2_097_152), "/s 后缀可省");
        assert_eq!(parse_speed_limit("1 GiB/s"), Some(1_073_741_824));
        assert_eq!(parse_speed_limit("512 B/s"), Some(512));
    }

    #[test]
    fn parse_speed_limit_rejects_empty_and_garbage() {
        assert_eq!(parse_speed_limit(""), None, "留空 = None（回退/保持语义）");
        assert_eq!(parse_speed_limit("   "), None);
        assert_eq!(parse_speed_limit("abc"), None, "非法 = None");
        assert_eq!(parse_speed_limit("1 MB/h"), None, "未知单位 = None");
        assert_eq!(parse_speed_limit("1.2.3 MB/s"), None);
    }
}

#[cfg(test)]
mod add_dialog_flow_tests {
    use crossterm::event::{KeyCode, KeyModifiers};

    use super::*;
    use crate::model::config::Config;
    use crate::model::Protocol;

    fn add_dlg(url: impl Into<String>, dir: impl Into<String>) -> Dialog {
        let mut d = crate::app::testutil::dialog(DialogKind::Add, 7);
        d.url.set(url);
        d.dir.set(dir);
        d.ck_type = CK_NONE;
        d.ck_sel = CK_NONE;
        d
    }

    #[tokio::test]
    async fn add_dialog_confirm_creates_task_with_normalized_dir() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-app-dlg");
        let reg = dir.join("registry.json").to_string_lossy().to_string();
        let mut app = App::new(Config::default(), reg);

        app.open_add_dialog();
        assert!(app.dialog.is_some());
        for c in "http://example.com/f.bin".chars() {
            app.on_key(KeyCode::Char(c), KeyModifiers::NONE);
        }
        app.on_key(KeyCode::Tab, KeyModifiers::NONE);
        app.dialog.as_mut().unwrap().dir.set("");
        for c in format!("{}/", dir.to_string_lossy()).chars() {
            app.on_key(KeyCode::Char(c), KeyModifiers::NONE);
        }
        app.on_key(KeyCode::Enter, KeyModifiers::NONE);
        assert!(app.dialog.is_none());
        assert_eq!(app.tasks.len(), 1);
        let t = &app.tasks[0];
        assert_eq!(t.name, "f.bin");
        assert_eq!(t.save_dir, dir.to_string_lossy());
        assert_eq!(t.state, TaskState::Queued);
        assert_eq!(
            t.concurrency,
            crate::model::config::DEFAULT_HTTP_CONCURRENCY
        );
        assert!(app
            .toast
            .as_deref()
            .is_some_and(|m| m.contains("已添加任务")));
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn add_only_button_creates_paused_task() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-dlg-addonly");
        let reg = dir.join("registry.json").to_string_lossy().to_string();
        let mut app = App::new(Config::default(), reg);
        app.dialog = Some(add_dlg(
            "http://example.com/paused.bin",
            dir.to_string_lossy().into_owned(),
        ));
        app.dlg_activate_add(9);
        assert!(app.dialog.is_none(), "仅添加后关闭对话框");
        assert_eq!(app.tasks.len(), 1);
        let t = &app.tasks[0];
        assert_eq!(t.name, "paused.bin");
        assert_eq!(t.state, TaskState::Paused, "仅添加 → 已暂停（D28）");
        assert!(!t.has_slot, "不占下载槽位");
        assert!(
            app.toast
                .as_deref()
                .is_some_and(|m| m.contains("已添加任务") && m.contains("已暂停，按空格开始下载")),
            "toast 钦定文案（D29）：{:?}",
            app.toast
        );
        app.selected = 0;
        app.toggle_pause();
        assert_eq!(
            app.tasks[0].state,
            TaskState::Queued,
            "空格继续 = 重新排队（统一路径，不检测空闲槽位）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn add_only_with_sidecar_resume_keeps_paused() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-dlg-addonly-sc");
        let mut app = App::new(
            Config::default(),
            dir.join("registry.json").to_string_lossy().into_owned(),
        );
        app.dialog = Some(add_dlg(
            "http://example.com/r.bin",
            dir.to_string_lossy().into_owned(),
        ));
        crate::app::testutil::preset_resume_sidecar(&dir);
        app.dlg_activate_add(9);
        assert!(app.dialog.is_none(), "仅添加后关闭");
        assert_eq!(app.tasks[0].name, "r.bin", "断点接续沿用原名");
        assert!(
            app.tasks[0].name_locked,
            "接续任务名随接续定稿（失效重下钉名）"
        );
        assert_eq!(app.tasks[0].state, TaskState::Paused, "接续任务同样落暂停");
        assert!(
            app.toast
                .as_deref()
                .is_some_and(|m| m.contains("发现有效断点") && m.contains("已暂停，按空格继续")),
            "接续 toast 钦定文案（D29）：{:?}",
            app.toast
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn confirm_add_resumes_by_path_even_with_different_url() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-dlg-pathbase");
        let mut app = App::new(
            Config::default(),
            dir.join("registry.json").to_string_lossy().into_owned(),
        );
        app.dialog = Some(add_dlg(
            "http://example.com/alias.bin",
            dir.to_string_lossy().into_owned(),
        ));
        let legacy = serde_json::json!({
            "version": 1,
            "url": "http://other.example/alias.bin",
            "final_url": null,
            "size": 1000,
            "etag": null,
            "last_modified": null,
            "block_size": 1_048_576,
            "block_count": 1,
            "blocks": [0],
            "downloaded": 0,
            "non_resumable": false,
            "expected": null,
            "task": {
                "id": 99,
                "added_at": 0,
                "save_dir": dir.to_string_lossy(),
                "concurrency": 4,
                "protocol": "Http"
            }
        });
        std::fs::write(dir.join("alias.bin.ezr"), legacy.to_string()).unwrap();
        app.dlg_confirm_add();
        assert!(app.dialog.is_none(), "确认后关闭");
        assert_eq!(app.tasks.len(), 1);
        assert_eq!(
            app.tasks[0].name, "alias.bin",
            "v1 旧台账不可续传（D98 无台账处理）：台账不占名，原名静默从头下载、不改道"
        );
        assert!(
            !app.tasks[0].resume_orphan,
            "旧台账非续传来源（resume_orphan 只属可续传接续，v1.44）"
        );
        assert!(
            std::path::Path::new(&dir.join("alias.bin.ezr")).exists(),
            "旧台账原样保留（不特判不清理，D98）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn guard_blocks_resume_when_incomplete_task_occupies_path() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-dlg-guard");
        let mut app = App::new(
            Config::default(),
            dir.join("registry.json").to_string_lossy().into_owned(),
        );
        let mut occupied = crate::model::sample_task();
        occupied.id = 9;
        occupied.name = "alias.bin".to_string();
        occupied.save_dir = dir.to_string_lossy().into_owned();
        occupied.url = "http://other.example/alias.bin".to_string();
        occupied.state = TaskState::Downloading;
        occupied.downloaded = 123;
        app.tasks.push(occupied);
        crate::app::testutil::preset_sidecar_named(&dir, "alias.bin");
        app.dialog = Some(add_dlg(
            "http://example.com/alias.bin",
            dir.to_string_lossy().into_owned(),
        ));
        app.dlg_confirm_add();
        assert!(app.dialog.is_none(), "确认后关闭");
        assert_eq!(app.tasks.len(), 2);
        assert_eq!(app.tasks[0].name, "alias.bin", "既有任务零影响");
        assert_eq!(app.tasks[0].downloaded, 123, "既有任务进度零影响");
        assert_eq!(
            app.tasks[1].name, "alias.bin.1",
            "v1.45 守卫臂：未完成任务占用同路径 → 序号改道（01-resume-sidecar-15）"
        );
        assert!(
            !app.tasks[1].resume_orphan,
            "守卫臂不接续 sidecar（占用态 sidecar 属存活任务）"
        );
        assert!(
            !app.toast.as_deref().unwrap_or_default().contains("断点"),
            "守卫臂静默（01-add-task-10 同口径）: {:?}",
            app.toast
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn completed_task_does_not_occupy_resume_path() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-dlg-guard-done");
        let mut app = App::new(
            Config::default(),
            dir.join("registry.json").to_string_lossy().into_owned(),
        );
        let mut done = crate::model::sample_task();
        done.id = 9;
        done.name = "alias.bin".to_string();
        done.save_dir = dir.to_string_lossy().into_owned();
        done.url = "http://other.example/alias.bin".to_string();
        done.state = TaskState::Completed;
        app.tasks.push(done);
        crate::app::testutil::preset_sidecar_named(&dir, "alias.bin");
        app.dialog = Some(add_dlg(
            "http://example.com/alias.bin",
            dir.to_string_lossy().into_owned(),
        ));
        app.dlg_confirm_add();
        assert_eq!(
            app.tasks[1].name, "alias.bin",
            "已完成不构成占用（v1.45 占用判定 1A）"
        );
        assert!(app.tasks[1].name_locked, "接续候选名钉住");
        assert!(
            app.tasks[1].resume_orphan,
            "孤儿 sidecar 候选待探测三要素裁决（v1.46）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn add_only_rejects_invalid_url_same_as_confirm() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-dlg-addonly-bad");
        let mut app = App::new(
            Config::default(),
            dir.join("registry.json").to_string_lossy().into_owned(),
        );
        app.dialog = Some(add_dlg("ftp://x/f.bin", ""));
        app.dlg_activate_add(9);
        assert!(app.dialog.is_some(), "非法 URL 拒绝，对话框保持");
        assert!(app.tasks.is_empty(), "无任务创建");
        assert!(app
            .toast
            .as_deref()
            .is_some_and(|m| m.contains("仅支持 http:// 或 https://")));
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn add_dialog_proxy_options_two_states() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-dlg-pdef");
        let reg = dir.join("registry.json").to_string_lossy().to_string();
        let mut cfg = Config::from_toml(
            "[[common.proxy]]\nname = \"a\"\ntype = \"socks5\"\nip = \"a\"\nport = 2\nusername = \"u\"\npassword = \"p\"\n[[common.proxy]]\nname = \"b\"\ntype = \"http\"\nip = \"b\"\nport = 3\n[[common.proxy]]\nname = \"c\"\ntype = \"https\"\nip = \"c\"\nport = 4\n",
        );
        cfg.warnings.clear();
        let mut app = App::new(cfg, reg);
        assert_eq!(
            app.proxy_options.len(),
            4,
            "直连 + 命名 a + 命名 b + 命名 c"
        );
        assert_eq!(app.proxy_labels[0], "直连");
        assert_eq!(
            app.proxy_labels[1], "a（socks5）",
            "命名条目显示名带类型标注（FR-01-89）"
        );
        assert_eq!(app.proxy_labels[2], "b（http）");
        assert_eq!(
            app.proxy_labels[3], "c（https）",
            "https 类型标注（v1.9 三值）"
        );
        app.open_add_dialog();
        let d = app.dialog.as_ref().unwrap();
        assert_eq!(d.proxy_sel, 0, "默认选中恒「直连」（v1.6 两态）");
        app.dialog
            .as_mut()
            .unwrap()
            .url
            .set("http://example.com/p.bin");
        app.dlg_confirm_add();
        assert_eq!(app.tasks.len(), 1);
        assert_eq!(
            app.tasks[0].proxy,
            crate::model::ProxyChoice::Direct,
            "默认直连写入任务"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();

        let reg2 = dir.join("registry2.json").to_string_lossy().to_string();
        let mut app2 = App::new(Config::default(), reg2);
        app2.open_add_dialog();
        assert_eq!(app2.proxy_options.len(), 1, "仅直连");
        assert_eq!(app2.dialog.as_ref().unwrap().proxy_sel, 0);
        app2.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn modify_dialog_prefills_applies_and_rejects_completed() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-dlg-mod");
        let reg = dir.join("registry.json").to_string_lossy().to_string();
        let mut cfg = Config::from_toml(
            "[[common.proxy]]\nname = \"a\"\ntype = \"http\"\nip = \"a\"\nport = 2\n[[common.proxy]]\nname = \"b\"\ntype = \"http\"\nip = \"b\"\nport = 3\n",
        );
        cfg.warnings.clear();
        let mut app = App::new(cfg, reg);
        app.tasks.push(crate::model::Task::new_queued(
            1,
            "m.bin".to_string(),
            Protocol::Http,
            "http://example.com/m.bin".to_string(),
            "/tmp".to_string(),
            2,
            5,
            Some(Checksum {
                algo: "SHA-256",
                value: "a".repeat(64),
            }),
            crate::model::ProxyChoice::Direct,
            0,
        ));
        app.selected = 0;
        app.on_key(KeyCode::Char('m'), KeyModifiers::NONE);
        let d = app.dialog.as_ref().expect("m 打开修改对话框");
        assert_eq!(d.kind, DialogKind::Modify);
        assert_eq!(d.conns.value, "2");
        assert_eq!(d.ck_type, 4, "SHA-256 下拉下标（NONE 首行 + 1）");
        assert_eq!(d.ck_value.value, "a".repeat(64));
        assert_eq!(d.proxy_sel, 0, "任务为 Direct → 预选直连");
        let d = app.dialog.as_mut().unwrap();
        d.conns.set("6");
        d.ck_type = CK_NONE;
        d.ck_sel = CK_NONE;
        d.ck_value.clear();
        d.proxy_sel = 1;
        app.dlg_confirm_modify();
        assert!(app.dialog.is_none());
        let t = &app.tasks[0];
        assert_eq!(t.concurrency, 6, "并发立即生效");
        assert!(t.checksum.is_none(), "选 NONE 确定 = 清除校验（v1.32）");
        assert_eq!(t.proxy, crate::model::ProxyChoice::Named("a".into()));
        assert!(app
            .toast
            .as_deref()
            .is_some_and(|m| m.contains("任务参数已更新")));
        assert!(dir.join("registry.json").exists(), "注册表已落盘");
        app.shutdown().await;

        let reg2 = dir.join("registry2.json").to_string_lossy().to_string();
        let mut app2 = App::new(Config::default(), reg2);
        app2.tasks.push(crate::model::Task::new_queued(
            1,
            "c.bin".to_string(),
            Protocol::Http,
            "http://example.com/c.bin".to_string(),
            "/tmp".to_string(),
            4,
            5,
            None,
            crate::model::ProxyChoice::Direct,
            0,
        ));
        app2.tasks[0].state = TaskState::Completed;
        app2.selected = 0;
        app2.filter = 1;
        app2.on_key(KeyCode::Char('m'), KeyModifiers::NONE);
        assert!(app2.dialog.is_none(), "已完成任务不弹对话框");
        assert!(app2
            .toast
            .as_deref()
            .is_some_and(|m| m.contains("不可修改")));
        app2.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn modify_confirm_empty_limit_backfills_config_default() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-dlg-mod-empty");
        let reg = dir.join("registry.json").to_string_lossy().to_string();
        let mut cfg = Config::from_toml("[common]\ntask_max_download_speed = 1048576\n");
        cfg.warnings.clear();
        let mut app = App::new(cfg, reg);
        app.tasks.push(crate::model::Task::new_queued(
            1,
            "m2.bin".to_string(),
            Protocol::Http,
            "http://example.com/m2.bin".to_string(),
            "/tmp".to_string(),
            2,
            5,
            None,
            crate::model::ProxyChoice::Direct,
            0,
        ));
        app.tasks[0].max_download_speed = 5120;
        app.selected = 0;
        app.on_key(KeyCode::Char('m'), KeyModifiers::NONE);
        let d = app.dialog.as_ref().expect("m 打开修改对话框");
        assert_eq!(d.kind, DialogKind::Modify);
        assert_eq!(
            d.down_limit.value, "5 KiB/s",
            "修改窗口预填当前限速（规范化单位显示，5120 = 5×1024）"
        );
        app.dialog.as_mut().unwrap().down_limit.clear();
        app.dlg_confirm_modify();
        assert!(app.dialog.is_none());
        assert_eq!(
            app.tasks[0].max_download_speed, 1_048_576,
            "清空确认 = 回填 config.toml 任务级默认限速，而非保留旧值 5120"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn fmt_speed_limit_canonical_units() {
        assert_eq!(fmt_speed_limit(0), "0", "0 = 不限速原样");
        assert_eq!(fmt_speed_limit(512), "512 B/s", "裸数字 B/s（bug23）");
        assert_eq!(
            fmt_speed_limit(500_000),
            "500000 B/s",
            "非 1024 倍数回退 B/s"
        );
        assert_eq!(fmt_speed_limit(1024), "1 KiB/s");
        assert_eq!(fmt_speed_limit(5120), "5 KiB/s");
        assert_eq!(fmt_speed_limit(1536), "1536 B/s", "非整倍数不拆小数");
        assert_eq!(fmt_speed_limit(1_048_576), "1 MiB/s");
        assert_eq!(fmt_speed_limit(1_073_741_824), "1 GiB/s");
        assert_eq!(
            fmt_speed_limit(u64::MAX),
            "18446744073709551615 B/s",
            "2^64-1 非 1024 倍数 → 裸 B/s"
        );
    }

    #[test]
    fn fmt_speed_limit_round_trips_through_parse() {
        for v in [
            0u64,
            1,
            512,
            5120,
            1536,
            500_000,
            1_048_576,
            2_500_000,
            1_073_741_824,
            u64::MAX,
        ] {
            assert_eq!(
                parse_speed_limit(&fmt_speed_limit(v)),
                Some(v),
                "fmt → parse 恒等：{v}"
            );
        }
    }

    #[tokio::test]
    async fn modify_window_shows_bare_number_as_b_per_s() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-dlg-mod-bps");
        let reg = dir.join("registry.json").to_string_lossy().to_string();
        let mut app = App::new(Config::default(), reg);
        app.tasks.push(crate::model::Task::new_queued(
            1,
            "bps.bin".to_string(),
            Protocol::Http,
            "http://example.com/bps.bin".to_string(),
            "/tmp".to_string(),
            2,
            5,
            None,
            crate::model::ProxyChoice::Direct,
            0,
        ));
        app.tasks[0].max_download_speed = 512;
        app.selected = 0;
        app.on_key(KeyCode::Char('m'), KeyModifiers::NONE);
        let d = app.dialog.as_ref().expect("m 打开修改对话框");
        assert_eq!(
            d.down_limit.value, "512 B/s",
            "纯数字 512 在修改窗口显示 512 B/s（bug23 验收判据）"
        );
        app.dlg_confirm_modify();
        assert_eq!(
            app.tasks[0].max_download_speed, 512,
            "预填规范形态确认不改值"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn add_dialog_prefills_dir_from_config_chain() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-dlg-prefill");
        let reg = dir.join("registry.json").to_string_lossy().to_string();
        let mut app = App::new(Config::default(), reg);
        app.open_add_dialog();
        let d = app.dialog.as_ref().unwrap();
        assert_eq!(
            d.dir.value,
            crate::model::config::default_download_dir(),
            "未配置 → 预填代码默认下载目录（FR-01-01 v1.38/D62）"
        );
        app.shutdown().await;

        let mut app2 = App::new(
            Config::default(),
            dir.join("r2.json").to_string_lossy().into_owned(),
        );
        app2.cfg.download_dir = Some("/tmp/qadl-home".to_string());
        app2.open_add_dialog();
        let d2 = app2.dialog.as_ref().unwrap();
        assert_eq!(
            d2.dir.value, "/tmp/qadl-home",
            "配置 download_dir → 预填配置值"
        );
        app2.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn add_dialog_confirm_normalizes_tilde_dir() {
        let Some(home) = crate::model::config::home_dir() else {
            return;
        };
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-dlg-tilde");
        let mut app = App::new(
            Config::default(),
            dir.join("registry.json").to_string_lossy().into_owned(),
        );
        let target = format!("{}-{}", "ezr-tilde-docs", std::process::id());
        app.dialog = Some(add_dlg("http://example.com/t.bin", format!("~/{target}")));
        app.dlg_confirm_add();
        assert_eq!(app.tasks.len(), 1, "任务创建");
        assert_eq!(
            app.tasks[0].save_dir,
            home.join(&target).to_string_lossy().to_string(),
            "保存目录 ~ 展开为主目录绝对路径（D62，不再字面落盘 ~ 目录）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn add_dialog_confirm_normalizes_relative_dir_to_cwd() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-dlg-rel");
        let cwd = std::env::current_dir().unwrap();
        let mut app = App::new(
            Config::default(),
            dir.join("registry.json").to_string_lossy().into_owned(),
        );
        app.dialog = Some(add_dlg("http://example.com/r.bin", "ezr-relsub-test/sub"));
        app.dlg_confirm_add();
        assert_eq!(app.tasks.len(), 1, "任务创建");
        assert_eq!(
            app.tasks[0].save_dir,
            cwd.join("ezr-relsub-test/sub")
                .to_string_lossy()
                .to_string(),
            "相对路径按创建时进程工作目录转绝对（D62）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }
}

#[cfg(test)]
mod cookies_flow_tests {
    use crossterm::event::{KeyCode, KeyModifiers};

    use super::*;
    use crate::model::config::Config;
    use crate::model::Protocol;

    fn mkapp(tag: &str) -> App {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-dlg-ck");
        let reg = dir
            .join(format!("{tag}.json"))
            .to_string_lossy()
            .to_string();
        App::new(Config::default(), reg)
    }

    #[test]
    fn cookies_raw_semantics_and_buf_roundtrip() {
        let mut b = MultiLineBuf::new();
        b.set_text("  k1=v1  \n\nk2=v2\n");
        assert_eq!(
            b.text(),
            "  k1=v1  \n\nk2=v2\n",
            "输入层原文往返保留（归一在确认落库点做，D114 分层）"
        );
        assert!(
            MultiLineBuf::new().text().is_empty(),
            "空缓冲 = 空串（空值不发头）"
        );
        let back = cookies_buf("k1=v1\nk2=v2");
        assert_eq!(
            back.lines
                .iter()
                .map(|l| l.value.as_str())
                .collect::<Vec<_>>(),
            vec!["k1=v1", "k2=v2"],
            "预填按 \\n 分行，多行原文回显"
        );
        assert_eq!(back.text(), "k1=v1\nk2=v2", "预填→取文往返不变");
        assert!(cookies_buf("").is_buffer_empty(), "空串 = 空缓冲");
        let mut single = MultiLineBuf::new();
        single.set_text("k1=v1; k2=v2");
        assert_eq!(
            single.text(),
            "k1=v1; k2=v2",
            "单行分号串原样保留（往返稳定）"
        );
    }

    #[tokio::test]
    async fn add_confirm_stores_normalized_cookies() {
        let mut app = mkapp("addck");
        app.open_add_dialog();
        {
            let d = app.dialog.as_mut().unwrap();
            d.url.set("http://example.com/ck.bin");
            d.cookies.set_text("  a=1  \n\n b=2 ");
        }
        app.dlg_confirm_add();
        assert!(app.dialog.is_none());
        let idx = app
            .tasks
            .iter()
            .position(|t| t.url == "http://example.com/ck.bin")
            .expect("任务已创建");
        assert_eq!(
            app.tasks[idx].cookies, "a=1; b=2",
            "添加确认落库 = 各行 trim 去空行以 ; 连接单串（D114）"
        );
        app.shutdown().await;
    }

    #[tokio::test]
    async fn add_confirm_empty_cookies_stores_empty() {
        let mut app = mkapp("addck-empty");
        app.open_add_dialog();
        {
            let d = app.dialog.as_mut().unwrap();
            d.url.set("http://example.com/nock.bin");
        }
        app.dlg_confirm_add();
        assert!(app.dialog.is_none());
        let idx = app
            .tasks
            .iter()
            .position(|t| t.url == "http://example.com/nock.bin")
            .expect("任务已创建");
        assert_eq!(
            app.tasks[idx].cookies, "",
            "Cookies 留空 = 落空串（D114 空值臂）"
        );
        app.shutdown().await;
    }

    #[tokio::test]
    async fn modify_dialog_cookies_prefill_writeback_and_clear() {
        let mut app = mkapp("modck");
        app.tasks.push(crate::model::Task::new_queued(
            1,
            "m.bin".to_string(),
            Protocol::Http,
            "http://example.com/m.bin".to_string(),
            "/tmp".to_string(),
            2,
            5,
            None,
            crate::model::ProxyChoice::Direct,
            0,
        ));
        app.tasks[0].cookies = "k1=v1\nk2=v2".to_string();
        app.selected = 0;
        app.open_modify_dialog();
        {
            let d = app.dialog.as_ref().unwrap();
            assert_eq!(d.kind, DialogKind::Modify);
            assert_eq!(
                d.cookies
                    .lines
                    .iter()
                    .map(|l| l.value.as_str())
                    .collect::<Vec<_>>(),
                vec!["k1=v1", "k2=v2"],
                "修改框 Cookies 预填：多行存储值按 \\n 回显原文"
            );
            assert_eq!(d.cookies.text(), "k1=v1\nk2=v2", "预填不改写原文");
        }
        app.dialog.as_mut().unwrap().cookies.set_text("sid=abc");
        app.dlg_confirm_modify();
        assert!(app.dialog.is_none(), "确认关闭对话框");
        assert_eq!(app.tasks[0].cookies, "sid=abc", "确认回写任务（原文口径）");
        app.open_modify_dialog();
        app.dialog.as_mut().unwrap().cookies.set_text("");
        app.dlg_confirm_modify();
        assert_eq!(app.tasks[0].cookies, "", "清空确认 = 清除（空值臂）");
        app.open_modify_dialog();
        app.dlg_confirm_modify();
        assert_eq!(
            app.tasks[0].cookies, "",
            "未触碰字段不回写（保持清除后的值）"
        );
        app.shutdown().await;
    }

    #[tokio::test]
    async fn cookies_focus_alt_enter_newlines_and_plain_enter_confirms() {
        let mut app = mkapp("ckkeys");
        app.open_add_dialog();
        app.dialog.as_mut().unwrap().focus_field(7);
        assert_eq!(
            app.dialog.as_ref().unwrap().focus,
            7,
            "Cookies = 添加框焦点 7（D111）"
        );
        for c in "k1=v1".chars() {
            app.on_key(KeyCode::Char(c), KeyModifiers::NONE);
        }
        app.on_key(KeyCode::Enter, KeyModifiers::ALT);
        for c in "k2=v2".chars() {
            app.on_key(KeyCode::Char(c), KeyModifiers::NONE);
        }
        {
            let d = app.dialog.as_ref().unwrap();
            assert_eq!(d.cookies.lines.len(), 2, "ALT+ENTER 换行生效（D113）");
            assert_eq!(d.cookies.trim_lines(), vec!["k1=v1", "k2=v2"]);
            assert_eq!(d.cookies.row, 1, "光标停在第二行");
        }
        app.dialog.as_mut().unwrap().url.clear();
        app.on_key(KeyCode::Enter, KeyModifiers::NONE);
        assert!(
            app.dialog.is_some(),
            "裸 Enter = 确认对话框（URL 空被拒不关窗）"
        );
        assert!(app
            .toast
            .as_deref()
            .is_some_and(|m| m.contains("请输入下载 URL")));
        app.on_key(KeyCode::Tab, KeyModifiers::NONE);
        assert_eq!(
            app.dialog.as_ref().unwrap().focus,
            8,
            "Tab 环绕：Cookies 7 → 立即下载 8（按钮顺延 D111）"
        );
        app.shutdown().await;
    }

    #[tokio::test]
    async fn cookies_line_limit_toast_at_64() {
        let mut app = mkapp("cklimit");
        app.open_add_dialog();
        app.dialog.as_mut().unwrap().focus_field(7);
        {
            let d = app.dialog.as_mut().unwrap();
            for i in 0..63 {
                d.cookies.newline();
                let _ = i;
            }
            d.cookies.line_mut().set("last");
        }
        assert_eq!(
            app.dialog.as_ref().unwrap().cookies.lines.len(),
            crate::multiline::MULTI_MAX_LINES,
            "预置到 64 行上限"
        );
        app.on_key(KeyCode::Enter, KeyModifiers::ALT);
        assert!(app.dialog.is_some());
        assert!(
            app.toast
                .as_deref()
                .is_some_and(|m| m == "⚠ Cookies 最多 64 行"),
            "第 65 行换行被拒 + toast（D113）：{:?}",
            app.toast
        );
        app.shutdown().await;
    }

    #[tokio::test]
    async fn cookies_nav_keys_and_char_routing() {
        let mut app = mkapp("cknav");
        app.open_add_dialog();
        app.dialog.as_mut().unwrap().focus_field(7);
        for c in "k1=v1".chars() {
            app.on_key(KeyCode::Char(c), KeyModifiers::NONE);
        }
        app.on_key(KeyCode::Enter, KeyModifiers::ALT);
        for c in "k2=v2".chars() {
            app.on_key(KeyCode::Char(c), KeyModifiers::NONE);
        }
        {
            let d = app.dialog.as_ref().unwrap();
            assert_eq!(d.cookies.lines.len(), 2, "两行就绪");
        }
        {
            let d = app.dialog.as_mut().unwrap();
            d.cookies.wrap = true;
            d.cookies.text_w = 68;
        }
        app.on_key(KeyCode::Up, KeyModifiers::NONE);
        assert_eq!(app.dialog.as_ref().unwrap().cookies.row, 0, "↑ 跨行上行");
        app.on_key(KeyCode::Down, KeyModifiers::NONE);
        assert_eq!(app.dialog.as_ref().unwrap().cookies.row, 1, "↓ 跨行下行");
        app.on_key(KeyCode::Home, KeyModifiers::NONE);
        {
            let d = app.dialog.as_ref().unwrap();
            assert_eq!(d.cookies.row, 0, "Home = 框首");
            assert_eq!(d.cookies.line().cursor, 0, "Home 列归零");
        }
        app.on_key(KeyCode::End, KeyModifiers::NONE);
        {
            let d = app.dialog.as_ref().unwrap();
            assert_eq!(d.cookies.row, 1, "End = 框尾");
            assert_eq!(d.cookies.line().cursor, d.cookies.line().len_chars());
        }
        for _ in 0..5 {
            app.on_key(KeyCode::Left, KeyModifiers::NONE);
        }
        {
            let d = app.dialog.as_ref().unwrap();
            assert_eq!(d.cookies.line().cursor, 0, "←×5 退到行首列");
        }
        app.on_key(KeyCode::Backspace, KeyModifiers::NONE);
        {
            let d = app.dialog.as_ref().unwrap();
            assert_eq!(
                d.cookies.trim_lines(),
                vec!["k1=v1k2=v2"],
                "Backspace 行首跨行合并（D113）"
            );
            assert_eq!(d.cookies.row, 0, "合并后光标落上行接缝");
            assert_eq!(d.cookies.line().cursor, 5, "接缝列 = 上行原长度");
        }
        app.on_key(KeyCode::Delete, KeyModifiers::NONE);
        {
            let d = app.dialog.as_ref().unwrap();
            assert_eq!(
                d.cookies.trim_lines(),
                vec!["k1=v12=v2"],
                "Delete 行内删除（D113）"
            );
        }
        let before = app.dialog.as_ref().unwrap().cookies.line().len_chars();
        app.on_key(KeyCode::Char('\u{1}'), KeyModifiers::NONE);
        assert_eq!(
            app.dialog.as_ref().unwrap().cookies.line().len_chars(),
            before,
            "控制字符不入盒"
        );
        app.shutdown().await;
    }

    #[tokio::test]
    async fn proxy_dropdown_tab_jumps_to_cookies() {
        let mut app = mkapp("cktab");
        app.open_add_dialog();
        app.dialog.as_mut().unwrap().focus_field(6);
        app.dialog.as_mut().unwrap().proxy_open = true;
        app.on_key(KeyCode::Tab, KeyModifiers::NONE);
        assert!(!app.dialog.as_ref().unwrap().proxy_open, "下拉关闭");
        assert_eq!(
            app.dialog.as_ref().unwrap().focus,
            7,
            "代理下拉 Tab → Cookies（焦点 7，D111）"
        );
        app.shutdown().await;
    }
}

#[cfg(test)]
mod dlg_hard {
    use super::*;
    use crate::model::config::Config;
    use crate::model::{Checksum, Protocol, ProxyChoice};

    fn mk_app_hard(tag: &str) -> App {
        let dir = crate::model::testenv::uniq_tmp_dir(tag);
        let reg = dir.join("registry.json").to_string_lossy().to_string();
        App::new(Config::default(), reg)
    }

    fn hard_task(name: &str, dir: &str, ck: Option<Checksum>) -> Task {
        Task::new_queued(
            1,
            name.into(),
            Protocol::Http,
            format!("http://example.com/{name}"),
            dir.into(),
            2,
            3,
            ck,
            ProxyChoice::Direct,
            unix_now(),
        )
    }

    #[test]
    fn dlg_hard_conns_from_input_range_guard() {
        assert_eq!(conns_from_input("16", 8), 16);
        assert_eq!(conns_from_input("0", 8), 8, "0 越下界回退");
        assert_eq!(conns_from_input("129", 8), 8, "129 越上界回退");
        assert_eq!(conns_from_input("x", 8), 8, "非数字回退");
    }

    #[test]
    fn dlg_hard_parse_speed_limit_rejects_overflow() {
        let big = "9".repeat(400);
        assert_eq!(parse_speed_limit(&big), None, "超长数字解析 inf → 拒绝");
        assert_eq!(parse_speed_limit("1024"), Some(1024));
        assert_eq!(parse_speed_limit(""), None);
    }

    #[tokio::test]
    async fn dlg_hard_register_new_task_selects_last_filtered() {
        let mut app = mk_app_hard("ezr-dlg-hard-reg");
        app.register_new_task(hard_task("one.bin", "/tmp/ezr-h1", None));
        app.register_new_task(hard_task("two.bin", "/tmp/ezr-h2", None));
        let flen = app.filtered().len();
        assert_eq!(flen, 2, "过滤 0 = 全量");
        assert_eq!(app.selected, flen - 1, "注册后选中尾部新任务");
        app.shutdown().await;
    }

    #[tokio::test]
    async fn dlg_hard_checksum_from_input_uses_selected_algo() {
        let mut app = mk_app_hard("ezr-dlg-hard-ck1");
        let raw = "ab".repeat(16);
        let res = app.checksum_from_input(1, &raw, 5);
        assert!(matches!(res, Some(Some(_))), "MD5 32 位合法 → 接受");
        app.shutdown().await;
    }

    #[tokio::test]
    async fn dlg_hard_delete_arm1_removes_files_and_clamps_selection() {
        let base = crate::model::testenv::uniq_tmp_dir("ezr-dlg-hard-del");
        let d1 = base.join("t1");
        let d2 = base.join("t2");
        std::fs::create_dir_all(&d1).ok();
        std::fs::create_dir_all(&d2).ok();
        std::fs::write(d2.join("two.bin"), b"x").ok();
        let mut app = mk_app_hard("ezr-dlg-hard-del2");
        app.register_new_task(hard_task("one.bin", &d1.to_string_lossy(), None));
        app.register_new_task(hard_task(
            "two.bin",
            &d2.to_string_lossy(),
            Some(Checksum {
                algo: CHECKSUM_ALGOS[0].0,
                value: "ab".repeat(32),
            }),
        ));
        assert_eq!(app.selected, 1);
        app.open_delete_dialog();
        assert!(app.dialog.is_some(), "删除对话框打开");
        assert_eq!(
            app.dialog.as_ref().unwrap().task_name,
            "two.bin",
            "删除对话框携带目标任务名"
        );
        app.dlg_activate_delete(1);
        assert!(app.dialog.is_none(), "确认后对话框关闭");
        assert_eq!(app.tasks.len(), 1, "任务移除");
        assert!(
            app.selected < app.filtered().len(),
            "删除后 selected 越界钳制"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&base).ok();
    }

    #[tokio::test]
    async fn dlg_hard_open_modify_dialog_preserves_task_fields() {
        let ck = Checksum {
            algo: CHECKSUM_ALGOS[0].0,
            value: "ab".repeat(32),
        };
        let mut t = hard_task("mod.bin", "/tmp/ezr-h-mod", Some(ck));
        t.max_download_speed = 12345;
        t.max_upload_speed = 6789;
        let (cd, cu) = (t.max_download_speed, t.max_upload_speed);
        let mut app = mk_app_hard("ezr-dlg-hard-mod");
        app.register_new_task(t);
        app.open_modify_dialog();
        let d = app.dialog.as_ref().expect("modify 对话框打开");
        assert_eq!(d.task_name, "mod.bin", "task_name 保留");
        assert_eq!(d.ck_type, 1, "MD5 → 下拉索引 1");
        assert_eq!(d.ck_sel, 1, "ck_sel 同步 ck_type");
        assert_eq!(d.conns.value, "2", "并发保留");
        assert_eq!(d.down_prefill, cd, "下行预填 = 任务限速");
        assert_eq!(d.up_prefill, cu, "上行预填 = 任务限速");
        assert_eq!(d.up_limit.value, fmt_speed_limit(cu), "上行文本保留");
        app.shutdown().await;
    }
}
