use crossterm::event::KeyCode;

use crate::multiline::MultiLineBuf;
use crate::textfield::TextInput;

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DialogKind {
    Add,

    Delete,

    Modify,

    AddBt,

    ModifyBt,
}

pub struct Dialog {
    pub kind: DialogKind,

    pub url: TextInput,

    pub dir: TextInput,

    pub conns: TextInput,

    pub conns_edited: bool,

    pub down_limit: TextInput,

    pub up_limit: TextInput,

    pub down_prefill: u64,

    pub up_prefill: u64,

    pub ck_type: usize,

    pub ck_value: TextInput,

    pub ck_open: bool,

    pub ck_sel: usize,

    pub proxy_sel: usize,

    pub proxy_open: bool,

    pub sequential: bool,

    pub focus: usize,

    pub task_name: String,

    pub task_id: Option<u32>,

    pub torrent: TextInput,

    pub torrent_lock: bool,

    pub bt_tree: Vec<BtNode>,

    pub bt_cursor: usize,

    pub bt_scroll: usize,

    pub bt_follow: bool,

    pub bt_prog_files: Vec<BtFile>,

    pub trackers: MultiLineBuf,

    pub cookies: MultiLineBuf,
}

impl Dialog {
    pub fn text_field_at(&self, focus: usize) -> Option<TextField> {
        match (self.kind, focus) {
            (DialogKind::Add, 0) => Some(TextField::Url),
            (DialogKind::Add, 1) | (DialogKind::AddBt, 1) => Some(TextField::Dir),
            (DialogKind::Add, 2) | (DialogKind::Modify, 0) => Some(TextField::Conns),
            (DialogKind::Add, 3) | (DialogKind::Modify, 1) => Some(TextField::DownLimit),
            (DialogKind::Add, 5) | (DialogKind::Modify, 3) => Some(TextField::CkValue),
            (DialogKind::AddBt, 0) => Some(TextField::Torrent),
            (DialogKind::AddBt, 3) | (DialogKind::ModifyBt, 1) => Some(TextField::Conns),
            (DialogKind::AddBt, 4) | (DialogKind::ModifyBt, 2) => Some(TextField::DownLimit),
            (DialogKind::AddBt, 5) | (DialogKind::ModifyBt, 3) => Some(TextField::UpLimit),
            _ => None,
        }
    }

    pub fn field_mut(&mut self, f: TextField) -> &mut TextInput {
        match f {
            TextField::Url => &mut self.url,
            TextField::Dir => &mut self.dir,
            TextField::Conns => &mut self.conns,
            TextField::DownLimit => &mut self.down_limit,
            TextField::UpLimit => &mut self.up_limit,
            TextField::CkValue => &mut self.ck_value,
            TextField::Torrent => &mut self.torrent,
        }
    }

    pub fn trackers_focus(&self) -> Option<usize> {
        match self.kind {
            DialogKind::AddBt => Some(8),
            DialogKind::ModifyBt => Some(6),
            _ => None,
        }
    }

    pub fn cookies_focus(&self) -> Option<usize> {
        match self.kind {
            DialogKind::Add => Some(7),
            DialogKind::Modify => Some(5),
            _ => None,
        }
    }

    pub fn focus_field(&mut self, f: usize) {
        self.focus = f;
        if self.trackers_focus() == Some(f) {
            self.trackers.to_last();
            self.trackers.follow = true;
        }
        if self.cookies_focus() == Some(f) {
            self.cookies.to_last();
            self.cookies.follow = true;
        }
        if let Some(t) = self.text_field_at(f) {
            self.field_mut(t).cursor_end();
        }
    }

    pub fn bt_rows(&self) -> Vec<(Vec<usize>, &BtNode)> {
        let mut out = Vec::new();
        let mut prefix = Vec::new();
        bt_visible_rows(&self.bt_tree, &mut prefix, &mut out);
        out
    }

    pub fn bt_row_count(&self) -> usize {
        bt_row_count(&self.bt_tree)
    }

    pub(super) fn bt_list_move(&mut self, delta: i32) {
        self.bt_follow = true;
        let n = self.bt_row_count() as i32;
        if n <= 0 {
            self.bt_cursor = 0;
            return;
        }
        self.bt_cursor = (self.bt_cursor as i32 + delta).clamp(0, n - 1) as usize;
    }

    pub(crate) fn bt_scroll_follow(&mut self, visible: usize) {
        let vis = visible.max(1);
        let n = self.bt_row_count();
        if self.bt_cursor < self.bt_scroll {
            self.bt_scroll = self.bt_cursor;
        }
        if self.bt_cursor >= self.bt_scroll + vis {
            self.bt_scroll = self.bt_cursor + 1 - vis;
        }
        let max = n.saturating_sub(vis);
        self.bt_scroll = self.bt_scroll.min(max);
    }

    fn bt_path_at_cursor(&self) -> Option<Vec<usize>> {
        self.bt_rows().get(self.bt_cursor).map(|(p, _)| p.clone())
    }

    pub(super) fn bt_toggle_cursor(&mut self) {
        if let Some(path) = self.bt_path_at_cursor() {
            bt_toggle_node(&mut self.bt_tree, &path);
            bt_sync_dir_states(&mut self.bt_tree);
        }
    }

    pub(super) fn bt_toggle_expand_at_cursor(&mut self) {
        let Some(path) = self.bt_path_at_cursor() else {
            return;
        };
        let expanded = self
            .bt_rows()
            .get(self.bt_cursor)
            .map(|(_, n)| n.expanded)
            .unwrap_or(false);
        bt_set_expanded(&mut self.bt_tree, &path, !expanded);
        self.bt_cursor = self.bt_cursor.min(self.bt_row_count().saturating_sub(1));
        self.bt_follow = true;
    }

    pub(super) fn bt_expand_cursor(&mut self, expand: bool) {
        if let Some(path) = self.bt_path_at_cursor() {
            bt_set_expanded(&mut self.bt_tree, &path, expand);
            self.bt_cursor = self.bt_cursor.min(self.bt_row_count().saturating_sub(1));
            self.bt_follow = true;
        }
    }

    pub(super) fn bt_select_all(&mut self, on: bool) {
        bt_set_all(&mut self.bt_tree, on);
        bt_sync_dir_states(&mut self.bt_tree);
    }

    pub(super) fn bt_invert(&mut self) {
        bt_invert_all(&mut self.bt_tree);
        bt_sync_dir_states(&mut self.bt_tree);
    }

    pub fn bt_counts(&self) -> (usize, usize) {
        bt_count_files(&self.bt_tree)
    }

    pub fn bt_selected_bytes(&self) -> u64 {
        bt_selected_bytes(&self.bt_tree)
    }

    pub(super) fn bt_flatten(&self) -> Vec<BtFile> {
        let mut out = Vec::new();
        bt_tree_files(&self.bt_tree, &mut out);
        out
    }

    pub(super) fn bt_list_focus(kind: DialogKind) -> usize {
        match kind {
            DialogKind::AddBt => 2,
            DialogKind::ModifyBt => 0,
            _ => 0,
        }
    }

    pub(crate) fn bt_progress_map(&self, tasks: &[Task]) -> Vec<(String, u64)> {
        let Some(id) = self.task_id else {
            return Vec::new();
        };
        let Some(t) = tasks.iter().find(|t| t.id == id) else {
            return Vec::new();
        };
        let pl = super::model::chunk_size(t.protocol).max(1);
        let done = u64::from(t.chunk_done.min(super::model::chunk_total(t.total, pl)));
        let mut off = 0u64;
        self.bt_prog_files
            .iter()
            .map(|f| {
                let start = off;
                off += f.size;
                let end = off;
                let d = if f.selected && f.size > 0 && done > 0 {
                    let p0 = start / pl;
                    let p1 = (end - 1) / pl;
                    let lo = p0.min(done - 1);
                    let hi = (p1 + 1).min(done);
                    (lo..hi)
                        .map(|p| {
                            let ps = p * pl;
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
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TextField {
    Url,

    Dir,

    Conns,

    DownLimit,

    UpLimit,

    CkValue,

    Torrent,
}

pub(super) fn proxy_dropdown_open_key(d: &mut Dialog, n: usize, code: KeyCode) {
    let n = n.max(1);
    match code {
        KeyCode::Up => {
            d.proxy_sel = (d.proxy_sel + n - 1) % n;
        }
        KeyCode::Down => {
            d.proxy_sel = (d.proxy_sel + 1) % n;
        }
        KeyCode::Home => d.proxy_sel = 0,
        KeyCode::End => d.proxy_sel = n - 1,
        KeyCode::Enter | KeyCode::Esc => d.proxy_open = false,
        KeyCode::Tab => {
            d.proxy_open = false;
            let f = match d.kind {
                DialogKind::Add => 7,
                DialogKind::Modify => 5,
                DialogKind::AddBt => 8,
                _ => 6,
            };
            d.focus_field(f);
        }
        KeyCode::BackTab => {
            d.proxy_open = false;
            let f = match d.kind {
                DialogKind::Add => 3,
                DialogKind::Modify => 1,
                DialogKind::AddBt => 5,
                _ => 3,
            };
            d.focus_field(f);
        }
        _ => d.proxy_open = false,
    }
}

pub(super) fn ck_dropdown_open_key(d: &mut Dialog, code: KeyCode) {
    match code {
        KeyCode::Up => {
            d.ck_sel = (d.ck_sel + CHECKSUM_ALGOS.len() - 1) % CHECKSUM_ALGOS.len();
            d.ck_type = d.ck_sel;
            if d.ck_type == CK_NONE {
                d.ck_value.clear();
            }
        }
        KeyCode::Down => {
            d.ck_sel = (d.ck_sel + 1) % CHECKSUM_ALGOS.len();
            d.ck_type = d.ck_sel;
            if d.ck_type == CK_NONE {
                d.ck_value.clear();
            }
        }
        KeyCode::Home => {
            d.ck_sel = 0;
            d.ck_type = 0;
            d.ck_value.clear();
        }
        KeyCode::End => {
            d.ck_sel = CHECKSUM_ALGOS.len() - 1;
            d.ck_type = d.ck_sel;
        }
        KeyCode::Enter | KeyCode::Esc => d.ck_open = false,
        KeyCode::Tab | KeyCode::BackTab => {
            d.ck_open = false;
            let f = match (d.kind, code) {
                (DialogKind::Add, KeyCode::Tab) => 5,
                (DialogKind::Add, KeyCode::BackTab) => 3,
                (_, KeyCode::Tab) => 3,
                _ => 1,
            };
            d.focus_field(f);
        }
        _ => d.ck_open = false,
    }
}

pub fn speed_unit_mult(unit: &str) -> Option<f64> {
    match unit {
        "" | "b" | "bps" => Some(1.0),
        "k" | "kb" | "kib" | "kbps" => Some(1024.0),
        "m" | "mb" | "mib" | "mbps" => Some(1_048_576.0),
        "g" | "gb" | "gib" | "gbps" => Some(1_073_741_824.0),
        _ => None,
    }
}

fn speed_unit_label(unit: &str) -> Option<&'static str> {
    match unit {
        "" => Some(""),
        "b" | "bps" => Some("B/s"),
        "k" | "kb" | "kib" | "kbps" => Some("KiB/s"),
        "m" | "mb" | "mib" | "mbps" => Some("MiB/s"),
        "g" | "gb" | "gib" | "gbps" => Some("GiB/s"),
        _ => None,
    }
}

pub fn canonical_speed_form(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let split = s
        .char_indices()
        .find(|(_, c)| !(c.is_ascii_digit() || *c == '.'))
        .map(|(i, _)| i)
        .unwrap_or(s.len());
    let (num, unit_raw) = s.split_at(split);
    if num.is_empty() || num.matches('.').count() > 1 {
        return None;
    }
    let n: f64 = num.parse().ok()?;
    if !n.is_finite() || n < 0.0 {
        return None;
    }
    let unit = unit_raw.trim().trim_end_matches("/s").trim().to_lowercase();
    let label = speed_unit_label(&unit)?;
    let num_disp = if num.contains('.') {
        num.to_string()
    } else {
        let t = num.trim_start_matches('0');
        if t.is_empty() {
            "0".to_string()
        } else {
            t.to_string()
        }
    };
    if label.is_empty() {
        return Some(num_disp);
    }
    Some(format!("{num_disp} {label}"))
}

fn speed_display_absorbs(buf: &TextInput, c: char) -> bool {
    if buf.cursor < buf.len_chars() {
        return false;
    }
    if !matches!(c, 'b' | 'B' | 'i' | 'I' | 's' | 'S' | '/') {
        return false;
    }
    match canonical_speed_form(&buf.value) {
        Some(canon) => canon == buf.value && canon.ends_with("/s"),
        None => false,
    }
}

pub fn normalize_speed_display(buf: &mut TextInput) {
    if let Some(canon) = canonical_speed_form(&buf.value) {
        if canon != buf.value {
            buf.set(canon);
        }
    }
}

pub fn insert_limit_char(buf: &mut TextInput, c: char) {
    if !(c.is_ascii_alphanumeric() || c == ' ' || c == '/' || c == '.') {
        return;
    }
    if speed_display_absorbs(buf, c) {
        return;
    }
    buf.insert(&c.to_string(), 32);
    normalize_speed_display(buf);
}

pub fn insert_conns_digit(d: &mut Dialog, c: char) {
    if !c.is_ascii_digit() {
        return;
    }
    if d.conns.len_chars() >= 2 && d.conns.cursor >= d.conns.len_chars() {
        d.conns.clear();
    }
    if d.conns.insert(&c.to_string(), 2) > 0 {
        d.conns_edited = true;
    }
}

pub(super) fn text_backspace(kind: DialogKind, d: &mut Dialog, focus: usize) -> bool {
    match (kind, focus) {
        (DialogKind::Add, 0) => {
            d.url.backspace();
            true
        }
        (DialogKind::Add, 1) | (DialogKind::AddBt, 1) => {
            d.dir.backspace();
            true
        }
        (DialogKind::Add, 2)
        | (DialogKind::Modify, 0)
        | (DialogKind::AddBt, 3)
        | (DialogKind::ModifyBt, 1) => {
            d.conns.backspace();
            d.conns_edited = true;
            true
        }
        (DialogKind::Add, 3)
        | (DialogKind::Modify, 1)
        | (DialogKind::AddBt, 4)
        | (DialogKind::ModifyBt, 2) => {
            d.down_limit.backspace();
            true
        }
        (DialogKind::AddBt, 5) | (DialogKind::ModifyBt, 3) => {
            d.up_limit.backspace();
            true
        }
        (DialogKind::Add, 5) | (DialogKind::Modify, 3) => {
            d.ck_value.backspace();
            true
        }
        (DialogKind::AddBt, 0) if d.torrent_lock => false,
        (DialogKind::AddBt, 0) => {
            d.torrent.backspace();
            true
        }
        (DialogKind::AddBt, 8) | (DialogKind::ModifyBt, 6) => {
            d.trackers.backspace();
            true
        }
        (DialogKind::Add, 7) | (DialogKind::Modify, 5) => {
            d.cookies.backspace();
            true
        }
        _ => false,
    }
}

pub(super) fn paste_sanitize(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

pub(super) fn dlg_apply_paste(kind: DialogKind, d: &mut Dialog, focus: usize, text: &str) -> bool {
    let clean = paste_sanitize(text);
    match (kind, focus) {
        (DialogKind::Add, 0) => d.url.insert(&clean, 300) > 0,
        (DialogKind::Add, 1) | (DialogKind::AddBt, 1) => d.dir.insert(&clean, 300) > 0,
        (DialogKind::Add, 2)
        | (DialogKind::Modify, 0)
        | (DialogKind::AddBt, 3)
        | (DialogKind::ModifyBt, 1) => {
            let digits: String = clean.chars().filter(|c| c.is_ascii_digit()).collect();
            if !digits.is_empty()
                && d.conns.cursor >= d.conns.len_chars()
                && d.conns.len_chars() >= 2
            {
                d.conns.clear();
            }
            let inserted = d.conns.insert(&digits, 2) > 0;
            d.conns_edited |= inserted;
            inserted
        }
        (DialogKind::Add, 3)
        | (DialogKind::Modify, 1)
        | (DialogKind::AddBt, 4)
        | (DialogKind::ModifyBt, 2) => {
            let s: String = clean
                .chars()
                .filter(|&c| c.is_ascii_alphanumeric() || c == ' ' || c == '/' || c == '.')
                .collect();
            if d.down_limit.insert(&s, 32) > 0 {
                normalize_speed_display(&mut d.down_limit);
                true
            } else {
                false
            }
        }
        (DialogKind::AddBt, 5) | (DialogKind::ModifyBt, 3) => {
            let s: String = clean
                .chars()
                .filter(|&c| c.is_ascii_alphanumeric() || c == ' ' || c == '/' || c == '.')
                .collect();
            if d.up_limit.insert(&s, 32) > 0 {
                normalize_speed_display(&mut d.up_limit);
                true
            } else {
                false
            }
        }
        (DialogKind::Add, 5) | (DialogKind::Modify, 3) => {
            if d.ck_type == CK_NONE {
                return false;
            }
            let hex: String = clean.chars().filter(|c| c.is_ascii_hexdigit()).collect();
            d.ck_value.insert(&hex, 128) > 0
        }
        (DialogKind::AddBt, 0) if d.torrent_lock => false,
        (DialogKind::AddBt, 0) => d.torrent.insert(&clean, 300) > 0,
        _ => false,
    }
}
