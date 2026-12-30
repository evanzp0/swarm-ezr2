const WIDE_RANGES: [(u32, u32); 6] = [
    (0x2E80, 0xA4CF),
    (0xAC00, 0xD7A3),
    (0xF900, 0xFAFF),
    (0xFF00, 0xFF60),
    (0x3000, 0x303F),
    (0xFFE0, 0xFFE6),
];

fn wide(c: u32) -> bool {
    WIDE_RANGES.iter().any(|&(lo, hi)| lo <= c && c <= hi)
}

fn zero_width(c: u32) -> bool {
    (0xFE00..=0xFE0F).contains(&c) || (0x200B..=0x200F).contains(&c) || c == 0x2060 || c == 0xFEFF
}

pub fn w(s: &str) -> usize {
    s.chars()
        .map(|c| {
            let u = c as u32;
            if zero_width(u) {
                0
            } else if wide(u) {
                2
            } else {
                1
            }
        })
        .sum()
}

pub fn truncate(s: &str, max: usize) -> String {
    if w(s) <= max {
        return s.to_string();
    }
    let budget = max.saturating_sub(1);
    let mut out = String::new();
    let mut acc = 0;
    for ch in s.chars() {
        let cw = w(&ch.to_string());
        if acc + cw > budget {
            break;
        }
        acc += cw;
        out.push(ch);
    }
    out.push('…');
    out
}

pub fn fold_name_dots(s: &str, max: usize) -> String {
    if w(s) <= max {
        return s.to_string();
    }
    let budget = max.saturating_sub(3);
    let mut out = String::new();
    let mut acc = 0;
    for ch in s.chars() {
        let cw = w(&ch.to_string());
        if acc + cw > budget {
            break;
        }
        acc += cw;
        out.push(ch);
    }
    out.push_str("...");
    out
}

fn char_byte_offset(s: &str, n: usize) -> usize {
    s.chars().take(n).map(char::len_utf8).sum()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldWin {
    pub value_x: u16,
    pub left_cut: bool,
    pub cols: Vec<u16>,
    pub win_lo: usize,
    pub win_hi: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDisplay {
    pub pre: String,
    pub post: String,
    pub win: FieldWin,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextInput {
    pub value: String,
    pub cursor: usize,
}

impl TextInput {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_value(value: impl Into<String>) -> Self {
        let mut t = Self {
            value: value.into(),
            cursor: 0,
        };
        t.cursor_end();
        t
    }

    pub fn len_chars(&self) -> usize {
        self.value.chars().count()
    }

    pub fn is_empty(&self) -> bool {
        self.value.is_empty()
    }

    pub fn clear(&mut self) {
        self.value.clear();
        self.cursor = 0;
    }

    pub fn set(&mut self, value: impl Into<String>) {
        self.value = value.into();
        self.cursor_end();
    }

    pub fn cursor_end(&mut self) {
        self.cursor = self.len_chars();
    }

    pub fn cursor_home(&mut self) {
        self.cursor = 0;
    }

    pub fn set_cursor(&mut self, cursor: usize) {
        self.cursor = cursor.min(self.len_chars());
    }

    pub fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn right(&mut self) {
        if self.cursor < self.len_chars() {
            self.cursor += 1;
        }
    }

    pub fn insert(&mut self, text: &str, cap: usize) -> usize {
        let room = cap.saturating_sub(self.len_chars());
        let taken: Vec<char> = text.chars().take(room).collect();
        let n = taken.len();
        if n > 0 {
            let mut off = char_byte_offset(&self.value, self.cursor);
            for c in taken {
                self.value.insert(off, c);
                off += c.len_utf8();
            }
            self.cursor += n;
        }
        n
    }

    pub fn backspace(&mut self) {
        if self.cursor > 0 {
            let off = char_byte_offset(&self.value, self.cursor - 1);
            self.value.remove(off);
            self.cursor -= 1;
        }
    }

    pub fn field_window(&self, ph: &str, budget: usize, focused: bool) -> FieldDisplay {
        let budget = budget.max(1);
        let mut win = FieldWin {
            value_x: 0,
            left_cut: false,
            cols: Vec::new(),
            win_lo: 0,
            win_hi: 0,
        };
        fn fill_cols(win: &mut FieldWin, widths: &[usize]) {
            win.cols.push(0);
            let mut acc = 0u16;
            for &cw in widths {
                acc += cw as u16;
                win.cols.push(acc);
            }
        }
        if self.value.is_empty() {
            win.cols.push(0);
            return FieldDisplay {
                pre: String::new(),
                post: truncate(ph, budget),
                win,
            };
        }
        let chars: Vec<char> = self.value.chars().collect();
        let widths: Vec<usize> = chars.iter().map(|c| w(&c.to_string())).collect();
        let total: usize = widths.iter().sum();
        let anchor = if focused {
            self.cursor.min(chars.len())
        } else {
            chars.len()
        };
        if total <= budget {
            win.win_lo = 0;
            win.win_hi = chars.len();
            fill_cols(&mut win, &widths);
            return if focused {
                FieldDisplay {
                    pre: chars[..anchor].iter().collect(),
                    post: chars[anchor..].iter().collect(),
                    win,
                }
            } else {
                FieldDisplay {
                    pre: String::new(),
                    post: self.value.clone(),
                    win,
                }
            };
        }
        let (lo, hi) = fit_window(&widths, anchor, budget);
        let left_cut = lo > 0;
        let right_cut = hi < chars.len();
        win.win_lo = lo;
        win.win_hi = hi;
        win.left_cut = left_cut;
        fill_cols(&mut win, &widths[lo..hi]);
        let (pre, post) = window_texts(&chars, anchor, lo, hi, focused, left_cut, right_cut);
        FieldDisplay { pre, post, win }
    }

    pub fn click_offset(win: &FieldWin, col: u16) -> usize {
        let rel = col
            .saturating_sub(win.value_x)
            .saturating_sub(u16::from(win.left_cut));
        let mut k = 0usize;
        while k + 1 < win.cols.len() {
            let (lo_c, hi_c) = (win.cols[k], win.cols[k + 1]);
            if rel >= lo_c && rel < hi_c {
                return win.win_lo + k + usize::from(rel > lo_c);
            }
            k += 1;
        }
        win.win_hi
    }

    pub fn delete_at_cursor(&mut self) {
        if self.cursor < self.len_chars() {
            let off = char_byte_offset(&self.value, self.cursor);
            self.value.remove(off);
        }
    }

    pub fn insert_at_cursor(&mut self, text: &str) {
        let mut off = char_byte_offset(&self.value, self.cursor);
        for c in text.chars() {
            self.value.insert(off, c);
            off += c.len_utf8();
            self.cursor += 1;
        }
    }

    #[must_use]
    pub fn split_at_cursor(&mut self) -> TextInput {
        let tail: String = self.value.chars().skip(self.cursor).collect();
        self.value = self.value.chars().take(self.cursor).collect();
        TextInput {
            value: tail,
            cursor: 0,
        }
    }
}

fn window_for(widths: &[usize], anchor: usize, b: usize) -> (usize, usize, usize) {
    let mut acc = 0usize;
    let mut hi = anchor;
    while hi < widths.len() && acc + widths[hi] <= b {
        acc += widths[hi];
        hi += 1;
    }
    let mut lo = anchor;
    while lo > 0 && acc + widths[lo - 1] <= b {
        lo -= 1;
        acc += widths[lo];
    }
    (lo, hi, acc)
}

fn need_of(lo: usize, hi: usize, len: usize) -> usize {
    usize::from(lo > 0) + usize::from(hi < len)
}

fn settled_window(
    lo: usize,
    hi: usize,
    acc: usize,
    len: usize,
    budget: usize,
    reserve: usize,
    seen: &[(usize, usize)],
) -> Option<(usize, usize)> {
    let need = need_of(lo, hi, len);
    if need == reserve || budget < 3 {
        return Some((lo, hi));
    }
    if acc + need <= budget && seen.contains(&(lo, hi)) {
        return Some((lo, hi));
    }
    None
}

fn fit_window(widths: &[usize], anchor: usize, budget: usize) -> (usize, usize) {
    let mut reserve = 0usize;
    let mut seen: Vec<(usize, usize)> = Vec::new();
    let mut steps = 0usize;
    loop {
        steps += 1;
        let b = budget.saturating_sub(reserve).max(1);
        let (lo, hi, acc) = window_for(widths, anchor, b);
        if let Some(win) = settled_window(lo, hi, acc, widths.len(), budget, reserve, &seen) {
            break win;
        }
        seen.push((lo, hi));
        reserve = need_of(lo, hi, widths.len());
        if steps > 8 {
            let (lo, hi, _) = window_for(widths, anchor, budget.saturating_sub(2).max(1));
            break (lo, hi);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn window_texts(
    chars: &[char],
    anchor: usize,
    lo: usize,
    hi: usize,
    focused: bool,
    left_cut: bool,
    right_cut: bool,
) -> (String, String) {
    let pre = if focused {
        if left_cut {
            format!("…{}", chars[lo..anchor].iter().collect::<String>())
        } else {
            chars[lo..anchor].iter().collect()
        }
    } else {
        "…".to_string()
    };
    let post = if focused {
        if right_cut {
            format!("{}…", chars[anchor..hi].iter().collect::<String>())
        } else {
            chars[anchor..hi].iter().collect()
        }
    } else {
        chars[lo..hi].iter().collect()
    };
    (pre, post)
}

enum OverWidth {
    ContinueAt(usize, usize),
    Fallthrough,
}

fn skip_spaces(chars: &[char], mut j: usize) -> usize {
    while j < chars.len() && chars[j] == ' ' {
        j += 1;
    }
    j
}

fn handle_over_width(
    chars: &[char],
    segs: &mut Vec<(usize, usize)>,
    start: usize,
    i: usize,
    brk: Option<usize>,
) -> OverWidth {
    if let Some(b) = brk {
        if b > start {
            segs.push((start, b - start));
            let j = skip_spaces(chars, b + 1);
            return OverWidth::ContinueAt(j, j);
        }
    }
    if i == start {
        segs.push((start, 1));
        return OverWidth::ContinueAt(start + 1, i + 1);
    }
    segs.push((start, i - start));
    OverWidth::Fallthrough
}

fn wrap_loop(chars: &[char], width: usize) -> Vec<(usize, usize)> {
    let mut segs: Vec<(usize, usize)> = Vec::new();
    let mut start = 0usize;
    let mut acc = 0usize;
    let mut brk: Option<usize> = None;
    let mut i = 0usize;
    while i < chars.len() {
        let cwid = w(&chars[i].to_string());
        if acc + cwid > width {
            match handle_over_width(chars, &mut segs, start, i, brk) {
                OverWidth::ContinueAt(s, next) => {
                    start = s;
                    acc = 0;
                    brk = None;
                    i = next;
                    continue;
                }
                OverWidth::Fallthrough => {
                    start = i;
                    acc = 0;
                    brk = None;
                }
            }
        }
        if chars[i] == ' ' {
            brk = Some(i);
        }
        acc += cwid;
        i += 1;
    }
    if start < chars.len() {
        segs.push((start, chars.len() - start));
    }
    segs
}

#[must_use]
pub fn wrap_segments(line: &str, width: usize) -> Vec<(usize, usize)> {
    let width = width.max(1);
    let chars: Vec<char> = line.chars().collect();
    if chars.is_empty() {
        return vec![(0, 0)];
    }
    wrap_loop(&chars, width)
}

#[must_use]
pub fn disp_window(s: &str, start: usize, cols: usize) -> String {
    if cols == 0 {
        return String::new();
    }
    let mut acc = 0usize;
    let mut out = String::new();
    for c in s.chars() {
        let cw = w(&c.to_string());
        if acc + cw <= start {
            acc += cw;
            continue;
        }
        if acc < start {
            acc += cw;
            continue;
        }
        if acc - start + cw > cols {
            break;
        }
        out.push(c);
        acc += cw;
    }
    out
}

#[cfg(test)]
mod multiline_primitive_tests {

    use super::*;

    #[test]
    fn wrap_segments_breaks_at_spaces_and_hard_tokens() {
        assert_eq!(wrap_segments("aaa bbb ccc", 7), vec![(0, 3), (4, 7)]);
        assert_eq!(wrap_segments("abcdef", 4), vec![(0, 4), (4, 2)]);
        assert_eq!(wrap_segments("", 10), vec![(0, 0)]);
        assert_eq!(
            wrap_segments("中文中文", 2),
            vec![(0, 1), (1, 1), (2, 1), (3, 1)]
        );
    }

    #[test]
    fn disp_window_slices_by_display_width() {
        assert_eq!(disp_window("abcdef", 2, 3), "cde");
        assert_eq!(disp_window("中文中文", 0, 3), "中", "宽字越右缘整字舍弃");
        assert_eq!(disp_window("中文", 1, 4), "文", "宽字跨左缘整字跳过");
        assert_eq!(disp_window("abc", 0, 0), "");
    }

    #[test]
    fn split_delete_insert_at_cursor_roundtrip() {
        let mut t = TextInput::with_value("abcd");
        t.set_cursor(2);
        let tail = t.split_at_cursor();
        assert_eq!(t.value, "ab");
        assert_eq!(t.cursor, 2, "前半段光标保持");
        assert_eq!((tail.value, tail.cursor), ("cd".to_string(), 0));
        t.insert_at_cursor("X");
        assert_eq!(t.value, "abX");
        t.delete_at_cursor();
        assert_eq!(t.value, "abX", "空缓冲行尾 delete 无操作");
        t.set_cursor(0);
        t.delete_at_cursor();
        assert_eq!(t.value, "bX", "行首 delete 删光标处字符");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn w_counts_cjk_double_and_zero_width_as_zero() {
        assert_eq!(w("ab"), 2);
        assert_eq!(w("中文"), 4);
        assert_eq!(w("a\u{FE0F}"), 1, "VS15 零宽");
        assert_eq!(w("\u{200B}"), 0, "零宽空格");
        assert_eq!(w(""), 0);
    }

    #[test]
    fn truncate_respects_display_width_budget() {
        assert_eq!(truncate("abc", 10), "abc");
        assert_eq!(truncate("中文中文", 5), "中文…");
        assert_eq!(truncate("abcdef", 0), "…");
    }

    #[test]
    fn fold_name_dots_caps_at_display_width_with_ascii_dots() {
        assert_eq!(fold_name_dots("short.bin", 32), "short.bin", "预算内原样");
        let exact = "a".repeat(32);
        assert_eq!(fold_name_dots(&exact, 32), exact, "恰 32 列原样");
        let long = "a".repeat(33);
        let folded = fold_name_dots(&long, 32);
        assert_eq!(
            folded,
            format!("{}...", "a".repeat(29)),
            "29 列 + 三个 ASCII 句点"
        );
        assert_eq!(w(&folded), 32, "折叠后总长含点共 32 列");
        let cjk16 = "中".repeat(16);
        assert_eq!(fold_name_dots(&cjk16, 32), cjk16, "16 个宽字符恰 32 列原样");
        let cjk17 = "中".repeat(17);
        let folded_cjk = fold_name_dots(&cjk17, 32);
        assert_eq!(
            folded_cjk,
            format!("{}...", "中".repeat(14)),
            "宽字符不劈半：14 字 28 列 + 3 点"
        );
        assert_eq!(w(&folded_cjk), 31, "宽字符边界折叠后 31 列（28+3）");
        let mixed = format!("{}中", "b".repeat(30));
        let folded20 = fold_name_dots(&mixed, 20);
        assert!(w(&folded20) <= 20, "小预算同样按显示宽度折叠: {folded20}");
        assert!(folded20.ends_with("..."));
        assert_eq!(fold_name_dots("ab", 0), "...", "预算 0 时仅句点（空主体）");
    }

    #[test]
    fn insert_at_cursor_and_capacity() {
        let mut t = TextInput::with_value("abc");
        assert_eq!(t.cursor, 3);
        t.left();
        assert_eq!(t.insert("X", 10), 1);
        assert_eq!(t.value, "abXc");
        assert_eq!(t.cursor, 3, "光标推进插入量");
        assert_eq!(t.insert("123456", 5), 1);
        assert_eq!(t.value, "abX1c");
        assert_eq!(t.cursor, 4);
        let mut t2 = TextInput::new();
        assert_eq!(t2.insert("中文", 10), 2);
        assert_eq!(t2.value, "中文");
        assert_eq!(t2.cursor, 2);
        assert_eq!(t2.insert("字", 2), 0, "容量已满");
    }

    #[test]
    fn backspace_clamps_and_moves_cursor() {
        let mut t = TextInput::with_value("abc");
        t.backspace();
        assert_eq!(t.value, "ab");
        assert_eq!(t.cursor, 2);
        t.cursor_home();
        t.backspace();
        assert_eq!(t.value, "ab", "行首退格无操作");
        assert_eq!(t.cursor, 0);
        let mut t2 = TextInput::with_value("中文");
        t2.backspace();
        assert_eq!(t2.value, "中", "多字节整字符删除");
    }

    #[test]
    fn cursor_movement_clamps_both_ends() {
        let mut t = TextInput::with_value("abc");
        t.right();
        assert_eq!(t.cursor, 3, "右移到尾钳制");
        t.left();
        t.left();
        assert_eq!(t.cursor, 1);
        t.left();
        t.left();
        assert_eq!(t.cursor, 0, "左移到头钳制");
        t.cursor_end();
        assert_eq!(t.cursor, 3);
        t.set_cursor(99);
        assert_eq!(t.cursor, 3, "set_cursor 越界钳尾");
        t.set_cursor(1);
        assert_eq!(t.cursor, 1);
    }

    #[test]
    fn set_and_clear_reset_cursor() {
        let mut t = TextInput::with_value("abc");
        t.clear();
        assert!(t.is_empty());
        assert_eq!(t.cursor, 0);
        t.set("中文");
        assert_eq!(t.cursor, 2, "set 光标迁尾");
    }

    #[test]
    fn field_window_windows_and_splits() {
        let mut t = TextInput::with_value("abcdef");
        t.set_cursor(2);
        let fd = t.field_window("", 10, true);
        assert_eq!(fd.pre, "ab");
        assert_eq!(fd.post, "cdef");
        assert_eq!(fd.win.win_lo, 0);
        assert_eq!(fd.win.win_hi, 6);
        assert_eq!(fd.win.cols, vec![0, 1, 2, 3, 4, 5, 6]);
        assert!(!fd.win.left_cut);

        let fd = t.field_window("", 10, false);
        assert_eq!(fd.pre, "");
        assert_eq!(fd.post, "abcdef");

        let val = "abcdefghijklmnopqrstuvwxyz";
        let mut t = TextInput::with_value(val);
        t.set_cursor(8);
        let fd = t.field_window("", 6, true);
        assert_eq!(fd.win.win_hi, 12, "右窗 = 预算内向右取满");
        assert_eq!(w(&fd.pre) + w(&fd.post), 6, "pre/post 拼接恰满预算");
        assert!(fd.pre.starts_with('…'));
        assert_eq!(fd.win.value_x, 0);
        let total_cols = *fd.win.cols.last().unwrap() as usize;
        assert_eq!(total_cols, 4, "窗口内容 = 4 窄字符（b=4 不动点）");

        let mut t = TextInput::with_value(val);
        t.set_cursor(16);
        let fd = t.field_window("", 6, true);
        assert_eq!(fd.win.win_lo, 16, "锚 = 光标：左侧只到锚");
        assert!(fd.post.ends_with('…'));

        let mut t = TextInput::with_value(val);
        t.set_cursor(0);
        let fd = t.field_window("", 6, true);
        assert_eq!(fd.win.win_lo, 0);
        assert!(!fd.win.left_cut);
    }

    #[test]
    fn field_window_cjk_atomic_window() {
        let mut t = TextInput::with_value("中文中文");
        t.set_cursor(4);
        let fd = t.field_window("", 3, true);
        assert_eq!(fd.win.win_lo, 3);
        assert_eq!(fd.win.win_hi, 4);
        assert_eq!(fd.pre, "…文");
        assert_eq!(fd.post, "");
        let t = TextInput::with_value("中文");
        let fd = t.field_window("", 10, true);
        assert_eq!(fd.win.cols, vec![0, 2, 4]);
    }

    #[test]
    fn field_window_unfocused_takes_tail_window() {
        let val = "abcdefghijklmnopqrstuvwxyz";
        let t = TextInput::with_value(val);
        let fd = t.field_window("", 6, false);
        assert_eq!(fd.pre, "…");
        assert_eq!(fd.post, "vwxyz");
        assert_eq!(fd.win.win_lo, 21);
        assert_eq!(fd.win.win_hi, 26);
        let t = TextInput::with_value("abcdef1234567890");
        let fd = t.field_window("", 6, false);
        assert_eq!(fd.pre, "…");
        assert_eq!(fd.post, "67890");
        assert_eq!((fd.win.win_lo, fd.win.win_hi), (11, 16));
        assert!(fd.win.left_cut);
        let t = TextInput::with_value("一二三四五");
        let fd = t.field_window("", 6, false);
        assert_eq!(fd.pre, "…");
        assert_eq!(fd.post, "四五", "CJK 原子尾窗（右裁不发生，无 …）");
        assert_eq!((fd.win.win_lo, fd.win.win_hi), (3, 5));
        let t = TextInput::new();
        let fd = t.field_window("占位提示", 20, false);
        assert!(fd.pre.is_empty());
        assert_eq!(fd.post, truncate("占位提示", 20));
    }

    #[test]
    fn field_window_clamps_stale_cursor_and_tail_anchor() {
        let t = TextInput::with_value("abc");
        let mut t2 = t.clone();
        t2.cursor = 99;
        let fd = t2.field_window("", 10, true);
        assert_eq!(fd.pre, "abc");
        assert!(fd.post.is_empty());
        assert_eq!(fd.win.win_hi, 3);
        let mut t = TextInput::with_value("abcdefghijklmnop");
        t.set_cursor(8);
        let fd = t.field_window("", 6, true);
        assert!(
            fd.pre.starts_with('…') && fd.post.ends_with('…'),
            "双缘裁剪指示"
        );
        assert_eq!(w(&fd.pre) + w(&fd.post), 6, "总宽 = 预算");
        assert!(fd.win.left_cut, "左缘裁剪指示发布");
        assert_eq!(
            fd.win.cols.len(),
            fd.win.win_hi - fd.win.win_lo + 1,
            "cols = 窗内字符数 + 1"
        );
        assert!(
            format!("{}{}", fd.pre, fd.post).contains('i'),
            "窗内含光标字符"
        );
        let t = TextInput::with_value("abcdefghijklmnop");
        let fd = t.field_window("", 6, true);
        assert!(!fd.post.ends_with('…'), "光标在尾右缘不裁");
        assert!(fd.pre.starts_with('…'));
        assert_eq!(fd.win.win_hi, 16);
    }

    #[test]
    fn field_window_empty_shows_placeholder() {
        let t = TextInput::new();
        let fd = t.field_window("/srv/downloads", 6, true);
        assert_eq!(fd.pre, "");
        assert_eq!(fd.post, "/srv/…");
        assert_eq!(fd.win.cols, vec![0], "空字段窗口空：点击任意处光标 0");
    }

    fn win(value_x: u16, left_cut: bool, cols: Vec<u16>, win_lo: usize, win_hi: usize) -> FieldWin {
        FieldWin {
            value_x,
            left_cut,
            cols,
            win_lo,
            win_hi,
        }
    }

    #[test]
    fn field_window_oscillation_minimal_repro_terminates() {
        let mut t = TextInput::with_value("a中a");
        t.set_cursor(1);
        let fd = t.field_window("", 3, true);
        assert_eq!((fd.win.win_lo, fd.win.win_hi), (0, 1), "保守收口窗口");
        assert_eq!(fd.pre, "a");
        assert_eq!(fd.post, "…");
        assert!(
            w(&fd.pre) + w(&fd.post) <= 3,
            "显示宽 ≤ 预算：{}+{}",
            w(&fd.pre),
            w(&fd.post)
        );
    }

    #[test]
    fn field_window_oscillation_family_terminates() {
        for k in 1..=15usize {
            let val = format!("a{}a", "中".repeat(k));
            let n = val.chars().count();
            let budget = 2 * k + 1;
            for &anchor in &[1usize, 1 + k / 2, k] {
                let mut t = TextInput::with_value(val.clone());
                t.set_cursor(anchor);
                let fd = t.field_window("", budget, true);
                assert!(
                    fd.win.win_lo <= anchor && anchor <= fd.win.win_hi,
                    "k={k} anchor={anchor}: 锚在窗内"
                );
                assert!(fd.win.win_hi <= n, "k={k} anchor={anchor}: 窗尾不越值域");
                let shown = w(&fd.pre) + w(&fd.post);
                assert!(
                    shown <= budget,
                    "k={k} anchor={anchor}: 显示宽 {shown} ≤ 预算 {budget}"
                );
            }
        }
        let val = format!("a{}a", "中".repeat(29));
        for &anchor in &[1usize, 15, 29] {
            let mut t = TextInput::with_value(val.clone());
            t.set_cursor(anchor);
            let fd = t.field_window("", 59, true);
            assert!(
                fd.win.win_lo <= anchor && anchor <= fd.win.win_hi,
                "anchor={anchor}: 锚在窗内"
            );
            assert!(
                w(&fd.pre) + w(&fd.post) <= 59,
                "anchor={anchor}: 显示宽 ≤ 预算"
            );
        }
    }

    #[test]
    fn click_offset_maps_columns_to_char_indices() {
        let narrow = win(35, false, vec![0, 1, 2, 3], 0, 3);
        assert_eq!(TextInput::click_offset(&narrow, 35), 0, "首字符列 → 前");
        assert_eq!(TextInput::click_offset(&narrow, 36), 1, "第 2 字符列 → 前");
        assert_eq!(TextInput::click_offset(&narrow, 37), 2, "第 3 字符列 → 前");
        assert_eq!(TextInput::click_offset(&narrow, 38), 3, "越末 → win_hi");
        assert_eq!(
            TextInput::click_offset(&narrow, 60),
            3,
            "右侧 padding → win_hi"
        );
        assert_eq!(TextInput::click_offset(&narrow, 34), 0, "label 区 → 窗口首");

        let wide = win(35, false, vec![0, 2, 4], 0, 2);
        assert_eq!(TextInput::click_offset(&wide, 35), 0, "宽字左半格 → 其前");
        assert_eq!(TextInput::click_offset(&wide, 36), 1, "宽字右半格 → 其后");
        assert_eq!(
            TextInput::click_offset(&wide, 37),
            1,
            "第 2 宽字左半格 → 其前"
        );
        assert_eq!(
            TextInput::click_offset(&wide, 38),
            2,
            "第 2 宽字右半格 → win_hi"
        );

        let cut = win(35, true, vec![0, 1, 2], 5, 7);
        assert_eq!(TextInput::click_offset(&cut, 35), 5, "指示符列 → 窗口首");
        assert_eq!(TextInput::click_offset(&cut, 36), 5, "首字符左半 → win_lo");
        assert_eq!(
            TextInput::click_offset(&cut, 37),
            6,
            "首字符右半 → 下一偏移"
        );

        let empty = win(35, false, vec![0], 0, 0);
        assert_eq!(TextInput::click_offset(&empty, 40), 0);
    }

    #[test]
    fn field_window_geometry_feeds_click_offset_roundtrip() {
        let mut t = TextInput::with_value("abc中文def");
        t.set_cursor(5);
        let mut fd = t.field_window("", 10, true);
        fd.win.value_x = 40;
        assert_eq!(TextInput::click_offset(&fd.win, 43), 3);
        assert_eq!(TextInput::click_offset(&fd.win, 44), 4);
    }

    #[test]
    fn field_window_zero_budget_unfocused_returns_empty_pre() {
        let t = TextInput::with_value("a");
        let fd = t.field_window("", 0, false);
        assert_eq!(fd.pre, "", "预算 0 非聚焦 → 前缀空");
        assert_eq!(fd.post, "a", "单字符后缀原样");
    }

    #[test]
    fn wrap_segments_breaks_at_word_boundary_and_skips_spaces() {
        let segs = wrap_segments("ab   c", 2);
        let text: Vec<&str> = segs.iter().map(|(s, n)| &"ab   c"[*s..*s + *n]).collect();
        assert_eq!(text, vec!["ab", " ", "c"], "断点臂 + 连续空格跳过");
        let segs2 = wrap_segments("ab  中", 3);
        assert_eq!(segs2, vec![(0, 2), (4, 1)], "断点臂：宽字符承接新段");
    }

    #[test]
    fn wrap_segments_word_break_then_overwide_char_pushes_single() {
        let segs = wrap_segments("a  中", 2);
        assert_eq!(segs, vec![(0, 1), (3, 1)], "断点后超宽单字逐字成段");
        let segs2 = wrap_segments("中文中", 2);
        assert_eq!(segs2, vec![(0, 1), (1, 1), (2, 1)], "超宽连排逐字成段");
        let segs3 = wrap_segments("", 4);
        assert_eq!(segs3, vec![(0, 0)], "空行早返回");
    }
}

#[cfg(test)]
mod tf_hard {
    use super::*;

    #[test]
    fn tf_hard_w_range_boundaries_and_zero_width_classes() {
        assert_eq!(w("a"), 1, "ASCII 窄字符");
        assert_eq!(w("\u{2E7F}"), 1, "CJK 首段下界外");
        assert_eq!(w("\u{2E80}"), 2, "CJK 首段下界");
        assert_eq!(w("\u{A4CF}"), 2, "CJK 首段上界");
        assert_eq!(w("\u{FF60}"), 2, "全角块上界");
        assert_eq!(w("\u{FF61}"), 1, "全角块上界外");
        assert_eq!(w("\u{FE00}"), 0, "变体选择符零宽");
        assert_eq!(w("\u{200B}"), 0, "零宽空格类");
        assert_eq!(w("\u{2060}"), 0, "词连接符零宽");
        assert_eq!(w("\u{FEFF}"), 0, "BOM 零宽");
    }

    #[test]
    fn tf_hard_is_empty_reflects_value() {
        assert!(TextInput::new().is_empty(), "空输入为空");
        assert!(!TextInput::with_value("x").is_empty(), "有值输入非空");
    }

    #[test]
    fn tf_hard_field_window_cursor_home_right_cut_window_exact() {
        let val = "abcdefghijklmnopqrstuvwxyz";
        let mut t = TextInput::with_value(val);
        t.set_cursor(0);
        let fd = t.field_window("", 6, true);
        assert_eq!(fd.win.win_lo, 0);
        assert_eq!(fd.win.win_hi, 5, "右裁窗：reserve 收敛一轮后 b=5");
        assert!(!fd.win.left_cut);
        assert_eq!(fd.post, "abcde…", "右裁尾指示");
        assert_eq!(fd.win.cols, vec![0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn tf_hard_field_window_tiny_budget_breaks_first_iteration() {
        let val = "abcdefghijklmnopqrstuvwxyz";
        let mut t = TextInput::with_value(val);
        t.set_cursor(0);
        let fd = t.field_window("", 2, true);
        assert_eq!(fd.win.win_hi, 2, "budget<3 首轮即按全预算取窗");
        assert_eq!(fd.post, "ab…");
        assert_eq!(fd.win.cols, vec![0, 1, 2]);
    }
}

#[cfg(test)]
mod hardening_survivor_kills {
    use super::*;

    #[test]
    fn right_moves_from_home_and_clamps_at_end() {
        let mut t = TextInput::with_value("abc");
        t.cursor_home();
        t.right();
        assert_eq!(t.cursor, 1, "right 自行首应 +1");
        t.set_cursor(t.len_chars());
        t.right();
        assert_eq!(t.cursor, 3, "right 在末尾应钳制不动");
    }

    #[test]
    fn click_offset_boundary_and_tail_map_to_window_edges() {
        let win = FieldWin {
            value_x: 2,
            left_cut: true,
            cols: vec![0, 3, 7],
            win_lo: 5,
            win_hi: 9,
        };
        assert_eq!(TextInput::click_offset(&win, 4), 6, "段中列映射");
        assert_eq!(TextInput::click_offset(&win, 7), 7, "第二段中列映射");
        assert_eq!(TextInput::click_offset(&win, 10), 9, "段尾越界列落 win_hi");
        assert_eq!(TextInput::click_offset(&win, 2), 5, "左裁偏移列起点");
    }

    #[test]
    fn insert_at_cursor_keeps_char_order_for_wide_chars() {
        let mut t = TextInput::new();
        t.insert_at_cursor("中文");
        assert_eq!(t.value, "中文");
        assert_eq!(t.cursor, 2);
    }

    #[test]
    fn wrap_segments_golden_battery() {
        assert_eq!(wrap_segments("aaa bbb ccc", 7), vec![(0, 3), (4, 7)]);
        assert_eq!(wrap_segments("abcdef", 4), vec![(0, 4), (4, 2)]);
        assert_eq!(
            wrap_segments("中文中文", 2),
            vec![(0, 1), (1, 1), (2, 1), (3, 1)]
        );
        assert_eq!(wrap_segments("", 10), vec![(0, 0)]);
        assert_eq!(wrap_segments(" ab c", 2), vec![(0, 2), (2, 1), (4, 1)]);
        assert_eq!(wrap_segments("ab cd", 3), vec![(0, 2), (3, 2)]);
        assert_eq!(wrap_segments("ab c   ", 3), vec![(0, 2), (3, 2)]);
        assert_eq!(wrap_segments("a  b", 2), vec![(0, 1), (3, 1)]);
        assert_eq!(wrap_segments("中文", 1), vec![(0, 1), (1, 1)]);
    }

    #[test]
    fn field_window_fits_full_and_marks_cut_edges() {
        let t = TextInput::with_value("abc");
        let d = t.field_window("ph", 10, true);
        assert_eq!(d.pre, "abc");
        assert_eq!(d.post, "");
        assert_eq!(d.win.win_lo, 0);
        assert_eq!(d.win.win_hi, 3);
        assert!(!d.win.left_cut);
        let long = TextInput::with_value("abcdefghij");
        let d2 = long.field_window("ph", 5, true);
        assert!(d2.win.left_cut, "光标在尾应左裁");
        assert!(d2.pre.starts_with('…'));
        assert_eq!(d2.win.win_hi, 10, "尾裁右界");
        assert_eq!(d2.win.win_lo, 6, "尾裁左界");
        assert_eq!(d2.win.value_x, 0);
        let mut tm = TextInput::with_value("abcdefghij");
        tm.set_cursor(4);
        let d4 = tm.field_window("ph", 5, true);
        assert!(d4.win.left_cut && d4.win.win_hi < 10, "光标居中两侧裁");
        let tw = TextInput::with_value("中中中中中");
        let d5 = tw.field_window("ph", 3, true);
        assert_eq!(d5.win.win_lo + d5.win.win_hi, 9, "宽字奇预算窗收敛");
        let mut t0 = TextInput::with_value("abcdefghij");
        t0.cursor_home();
        let d3 = t0.field_window("ph", 5, true);
        assert!(d3.post.ends_with('…'), "光标在首应右裁");
    }
}
