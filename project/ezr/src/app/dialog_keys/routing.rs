use crossterm::event::KeyCode;

use super::{Dialog, DialogKind, CAP_CK_HEX, CAP_CONNS_DIGITS, CAP_TEXT};
use crate::app::CHECKSUM_ALGOS;
use crate::model::checksum::CK_NONE;
use crate::textfield::TextInput;

const CK_DROPDOWN_LEN: usize = CHECKSUM_ALGOS.len() + 1;

pub const CAP_LIMIT: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TextField {
    Url,
    Dir,
    Conns,
    DownLimit,
    UpLimit,
    CkValue,
}

pub fn text_field_at(kind: DialogKind, focus: usize) -> Option<TextField> {
    match (kind, focus) {
        (DialogKind::Add, 0) => Some(TextField::Url),
        (DialogKind::Add, 1) => Some(TextField::Dir),
        (DialogKind::Add, 2)
        | (DialogKind::Modify, 0)
        | (DialogKind::AddBt, 3)
        | (DialogKind::ModifyBt, 1) => Some(TextField::Conns),
        (DialogKind::Add, 3)
        | (DialogKind::AddBt, 4)
        | (DialogKind::Modify, 1)
        | (DialogKind::ModifyBt, 2) => Some(TextField::DownLimit),
        (DialogKind::AddBt, 5) | (DialogKind::ModifyBt, 3) => Some(TextField::UpLimit),
        (DialogKind::Add, 5) | (DialogKind::Modify, 3) => Some(TextField::CkValue),
        _ => None,
    }
}

impl Dialog {
    pub fn field_mut(&mut self, f: TextField) -> &mut TextInput {
        match f {
            TextField::Url => &mut self.url,
            TextField::Dir => &mut self.dir,
            TextField::Conns => &mut self.conns,
            TextField::DownLimit => &mut self.down_limit,
            TextField::UpLimit => &mut self.up_limit,
            TextField::CkValue => &mut self.ck_value,
        }
    }

    pub fn focus_field(&mut self, f: usize) {
        self.focus = f;
        if self.cookies_focus() == Some(f) {
            self.cookies.to_last();
            self.cookies.follow = true;
        }
        if self.trackers_focus() == Some(f) {
            self.trackers.to_last();
            self.trackers.follow = true;
        }
        if let Some(t) = text_field_at(self.kind, f) {
            self.field_mut(t).cursor_end();
        }
    }
}

pub fn push_hex_capped(d: &mut Dialog, c: char) {
    if d.ck_type == CK_NONE {
        return;
    }
    if c.is_ascii_hexdigit() && d.ck_value.len_chars() < CAP_CK_HEX {
        d.ck_value.insert(&c.to_string(), CAP_CK_HEX);
    }
}

pub fn insert_conns_digit(d: &mut Dialog, c: char) {
    if !c.is_ascii_digit() {
        return;
    }
    if d.conns.len_chars() >= CAP_CONNS_DIGITS && d.conns.cursor >= d.conns.len_chars() {
        d.conns.clear();
    }
    if d.conns.insert(&c.to_string(), CAP_CONNS_DIGITS) > 0 {
        d.conns_edited = true;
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

pub fn speed_unit_mult(unit: &str) -> Option<f64> {
    match unit {
        "" | "b" | "bps" => Some(1.0),
        "k" | "kb" | "kib" | "kbps" => Some(1024.0),
        "m" | "mb" | "mib" | "mbps" => Some(1_048_576.0),
        "g" | "gb" | "gib" | "gbps" => Some(1_073_741_824.0),
        _ => None,
    }
}

pub fn canonical_speed_form(raw: &str) -> Option<String> {
    let (_, num, unit) = crate::app::dialogs::parse_speed_raw(raw)?;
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

pub(super) const fn kind_add() -> DialogKind {
    DialogKind::Add
}

pub fn dropdown_open_key(d: &mut Dialog, code: KeyCode) {
    fn select(d: &mut Dialog, i: usize) {
        d.ck_sel = i;
        d.ck_type = i;
        if i == CK_NONE {
            d.ck_value.clear();
        }
    }
    match code {
        KeyCode::Up => select(d, (d.ck_sel + CK_DROPDOWN_LEN - 1) % CK_DROPDOWN_LEN),
        KeyCode::Down => select(d, (d.ck_sel + 1) % CK_DROPDOWN_LEN),
        KeyCode::Home => select(d, CK_NONE),
        KeyCode::End => select(d, CK_DROPDOWN_LEN - 1),
        KeyCode::Enter | KeyCode::Esc => d.ck_open = false,
        KeyCode::Tab => {
            d.ck_open = false;
            d.focus_field(if d.kind == DialogKind::Add { 5 } else { 3 });
        }
        KeyCode::BackTab => {
            d.ck_open = false;
            d.focus_field(if d.kind == DialogKind::Add { 3 } else { 1 });
        }
        _ => d.ck_open = false,
    }
}

pub fn proxy_dropdown_open_key(d: &mut Dialog, n: usize, code: KeyCode) {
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
                DialogKind::AddBt => 7,
                DialogKind::ModifyBt => 5,
                _ => 5,
            };
            d.focus_field(f);
        }
        KeyCode::BackTab => {
            d.proxy_open = false;
            let f = match d.kind {
                DialogKind::Add => 5,
                DialogKind::AddBt => 5,
                DialogKind::ModifyBt => 3,
                _ => 3,
            };
            d.focus_field(f);
        }
        _ => d.proxy_open = false,
    }
}

pub fn text_backspace(kind: DialogKind, d: &mut Dialog, focus: usize) -> bool {
    match (kind, focus) {
        (DialogKind::Add, 0) => {
            d.url.backspace();
            true
        }
        (DialogKind::Add, 1) => {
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
        | (DialogKind::AddBt, 4)
        | (DialogKind::Modify, 1)
        | (DialogKind::ModifyBt, 2) => {
            d.down_limit.backspace();
            true
        }
        (DialogKind::AddBt, 5) | (DialogKind::ModifyBt, 3) => {
            d.up_limit.backspace();
            true
        }
        (DialogKind::Add, 5) | (DialogKind::Modify, 3) => {
            if d.ck_type == CK_NONE {
                return true;
            }
            d.ck_value.backspace();
            true
        }
        (DialogKind::AddBt, 0) => {
            if d.bt_magnet.is_some() {
                return false;
            }
            d.torrent.backspace();
            true
        }
        (DialogKind::AddBt, 1) => {
            d.dir.backspace();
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

pub fn text_char(kind: DialogKind, d: &mut Dialog, focus: usize, c: char) -> bool {
    match (kind, focus) {
        (DialogKind::Add, 0) => {
            d.url.insert(&c.to_string(), CAP_TEXT);
            true
        }
        (DialogKind::Add, 1) => {
            d.dir.insert(&c.to_string(), CAP_TEXT);
            true
        }
        (DialogKind::Add, 2) | (DialogKind::Modify, 0) => {
            insert_conns_digit(d, c);
            true
        }
        (DialogKind::Add, 3)
        | (DialogKind::AddBt, 4)
        | (DialogKind::Modify, 1)
        | (DialogKind::ModifyBt, 2) => {
            insert_limit(&mut d.down_limit, c);
            true
        }
        (DialogKind::AddBt, 5) | (DialogKind::ModifyBt, 3) => {
            insert_limit(&mut d.up_limit, c);
            true
        }
        _ => false,
    }
}

pub fn insert_limit(buf: &mut TextInput, c: char) {
    if !(c.is_ascii_alphanumeric() || c == ' ' || c == '/' || c == '.') {
        return;
    }
    if speed_display_absorbs(buf, c) {
        return;
    }
    buf.insert(&c.to_string(), CAP_LIMIT);
    normalize_speed_display(buf);
}

#[cfg(test)]
mod routing_pending_hard {
    use super::*;

    fn dlg(kind: DialogKind) -> Dialog {
        crate::app::testutil::dialog(kind, 0)
    }

    #[test]
    fn text_field_at_covers_every_typed_arm() {
        assert_eq!(text_field_at(DialogKind::Add, 0), Some(TextField::Url));
        assert_eq!(text_field_at(DialogKind::Add, 1), Some(TextField::Dir));
        assert_eq!(text_field_at(DialogKind::Add, 2), Some(TextField::Conns));
        assert_eq!(text_field_at(DialogKind::Modify, 0), Some(TextField::Conns));
        assert_eq!(text_field_at(DialogKind::AddBt, 3), Some(TextField::Conns));
        assert_eq!(
            text_field_at(DialogKind::ModifyBt, 1),
            Some(TextField::Conns)
        );
        assert_eq!(
            text_field_at(DialogKind::Add, 3),
            Some(TextField::DownLimit)
        );
        assert_eq!(
            text_field_at(DialogKind::AddBt, 4),
            Some(TextField::DownLimit)
        );
        assert_eq!(
            text_field_at(DialogKind::Modify, 1),
            Some(TextField::DownLimit)
        );
        assert_eq!(
            text_field_at(DialogKind::ModifyBt, 2),
            Some(TextField::DownLimit)
        );
        assert_eq!(
            text_field_at(DialogKind::AddBt, 5),
            Some(TextField::UpLimit)
        );
        assert_eq!(
            text_field_at(DialogKind::ModifyBt, 3),
            Some(TextField::UpLimit)
        );
        assert_eq!(text_field_at(DialogKind::Add, 5), Some(TextField::CkValue));
        assert_eq!(
            text_field_at(DialogKind::Modify, 3),
            Some(TextField::CkValue)
        );
        assert_eq!(text_field_at(DialogKind::Add, 4), None);
    }

    #[test]
    fn proxy_dropdown_tab_backtab_addbt_focus() {
        let mut d = dlg(DialogKind::AddBt);
        proxy_dropdown_open_key(&mut d, 2, KeyCode::Tab);
        assert_eq!(d.focus, 7, "AddBt 代理下拉 Tab 归焦 7");
        assert!(!d.proxy_open);
        let mut d2 = dlg(DialogKind::AddBt);
        proxy_dropdown_open_key(&mut d2, 2, KeyCode::BackTab);
        assert_eq!(d2.focus, 5, "AddBt 代理下拉 BackTab 归焦 5");
        assert!(!d2.proxy_open);
    }

    #[test]
    fn proxy_dropdown_up_wraps_to_last() {
        let mut d = dlg(DialogKind::Add);
        d.proxy_sel = 0;
        proxy_dropdown_open_key(&mut d, 3, KeyCode::Up);
        assert_eq!(d.proxy_sel, 2, "Up 从 0 回绕到 n-1");
        proxy_dropdown_open_key(&mut d, 3, KeyCode::Down);
        assert_eq!(d.proxy_sel, 0, "Down 前进并回绕");
    }

    #[test]
    fn text_backspace_bt_dir_and_cookie_arms() {
        let mut bt = dlg(DialogKind::AddBt);
        bt.dir.insert("xy", CAP_TEXT);
        assert!(text_backspace(DialogKind::AddBt, &mut bt, 1));
        assert_eq!(bt.dir.value, "x", "AddBt 目录字段退格");
        let mut d = dlg(DialogKind::Add);
        d.cookies.set_text("ab");
        d.cookies.to_last();
        assert!(text_backspace(DialogKind::Add, &mut d, 7));
        assert_eq!(d.cookies.line().value, "a", "Add cookies 字段退格");
        let mut m = dlg(DialogKind::Modify);
        m.cookies.set_text("cd");
        m.cookies.to_last();
        assert!(text_backspace(DialogKind::Modify, &mut m, 5));
        assert_eq!(m.cookies.line().value, "c", "Modify cookies 字段退格");
    }

    #[test]
    fn text_char_dir_and_bt_uplimit_arms() {
        let mut d = dlg(DialogKind::Add);
        assert!(text_char(DialogKind::Add, &mut d, 1, 'z'));
        assert_eq!(d.dir.value, "z", "Add 目录字段字符");
        let mut bt = dlg(DialogKind::AddBt);
        assert!(text_char(DialogKind::AddBt, &mut bt, 5, '1'));
        assert_eq!(bt.up_limit.value, "1", "AddBt 上传限速字段字符");
        let mut mb = dlg(DialogKind::ModifyBt);
        assert!(text_char(DialogKind::ModifyBt, &mut mb, 3, '2'));
        assert_eq!(mb.up_limit.value, "2", "ModifyBt 上传限速字段字符");
    }

    #[test]
    fn insert_limit_accepts_space_slash_dot() {
        let mut b1 = TextInput::with_value("");
        insert_limit(&mut b1, ' ');
        assert_eq!(b1.value, " ", "空格属限速合法字符");
        let mut b2 = TextInput::with_value("");
        insert_limit(&mut b2, '/');
        assert_eq!(b2.value, "/", "斜杠属限速合法字符");
        let mut b3 = TextInput::with_value("");
        insert_limit(&mut b3, '.');
        assert_eq!(b3.value, ".", "小数点属限速合法字符");
        let mut b4 = TextInput::with_value("");
        insert_limit(&mut b4, 'a');
        assert_eq!(b4.value, "a", "字母属限速合法字符");
    }

    #[test]
    fn insert_conns_digit_reject_keeps_unedited_flag() {
        let mut d = dlg(DialogKind::Add);
        d.conns.set("12");
        d.conns.set_cursor(0);
        insert_conns_digit(&mut d, '3');
        assert_eq!(d.conns.value, "12", "满容量光标居中拒绝续入");
        assert!(!d.conns_edited, "拒绝时不得置编辑标记");
    }

    #[test]
    fn canonical_speed_form_unit_family_b_g_and_empty() {
        assert_eq!(canonical_speed_form("512").as_deref(), Some("512"));
        assert_eq!(canonical_speed_form("512b").as_deref(), Some("512 B/s"));
        assert_eq!(canonical_speed_form("2g").as_deref(), Some("2 GiB/s"));
    }

    #[test]
    fn insert_limit_midcursor_inserts_and_tail_absorb_boundary() {
        let mut b = TextInput::with_value("1 MiB/s");
        b.set_cursor(2);
        insert_limit(&mut b, 's');
        assert_eq!(b.value, "1 sMiB/s", "光标居中不吸收直接插入");
        let mut t = TextInput::with_value("512");
        insert_limit(&mut t, 'b');
        assert_eq!(t.value, "512 B/s", "光标在尾未成形 /s 时插入并规范化");
    }
}
