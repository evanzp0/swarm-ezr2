use crate::textfield::{w, wrap_segments, TextInput};

pub const MULTI_MAX_LINES: usize = 64;

pub type VisualPos = (Vec<(usize, usize, usize)>, usize, usize);

#[derive(Debug)]
pub struct MultiLineBuf {
    pub lines: Vec<TextInput>,

    pub row: usize,

    pub view: usize,

    pub view_x: usize,

    pub follow: bool,

    pub max_scroll: usize,

    pub max_scroll_x: usize,

    pub text_w: usize,

    pub wrap: bool,
}

impl Default for MultiLineBuf {
    fn default() -> Self {
        Self::new()
    }
}

impl MultiLineBuf {
    #[must_use]
    pub fn new() -> Self {
        Self {
            lines: vec![TextInput::new()],
            row: 0,
            view: 0,
            view_x: 0,
            follow: true,
            max_scroll: 0,
            max_scroll_x: 0,
            text_w: 0,
            wrap: true,
        }
    }

    pub fn reset(&mut self) {
        self.lines = vec![TextInput::new()];
        self.row = 0;
        self.view = 0;
        self.view_x = 0;
        self.follow = true;
        self.max_scroll = 0;
        self.max_scroll_x = 0;
        self.text_w = 0;
        self.wrap = true;
    }

    pub fn set_text(&mut self, text: &str) {
        self.reset();
        self.insert_str(text);
        self.row = 0;
        self.lines[0].cursor_home();
        self.follow = false;
        self.view = 0;
    }

    pub fn line(&self) -> &TextInput {
        &self.lines[self.row.min(self.lines.len() - 1)]
    }

    pub fn line_mut(&mut self) -> &mut TextInput {
        let row = self.row.min(self.lines.len() - 1);
        &mut self.lines[row]
    }

    #[must_use]
    pub fn is_buffer_empty(&self) -> bool {
        self.lines.len() == 1 && self.lines[0].value.is_empty()
    }

    #[must_use]
    pub fn text(&self) -> String {
        self.lines
            .iter()
            .map(|l| l.value.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[must_use]
    pub fn trim_lines(&self) -> Vec<String> {
        self.lines
            .iter()
            .map(|l| l.value.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect()
    }

    pub fn newline(&mut self) -> bool {
        if self.lines.len() >= MULTI_MAX_LINES {
            return false;
        }
        let rest = self.line_mut().split_at_cursor();
        self.lines.insert(self.row + 1, rest);
        self.row += 1;
        self.follow = true;
        true
    }

    pub fn backspace(&mut self) {
        let before = (
            self.row,
            self.lines.len(),
            self.line().cursor,
            self.line().len_chars(),
        );
        if self.row == 0 {
            self.line_mut().backspace();
        } else {
            let at_start = self.line().cursor == 0;
            if at_start {
                let cur = self.lines.remove(self.row);
                self.row -= 1;
                let junction = self.lines[self.row].len_chars();
                self.lines[self.row].cursor_end();
                self.lines[self.row].insert_at_cursor(&cur.value);
                self.lines[self.row].set_cursor(junction);
            } else {
                self.line_mut().backspace();
            }
        }
        let after = (
            self.row,
            self.lines.len(),
            self.line().cursor,
            self.line().len_chars(),
        );
        if before != after {
            self.follow = true;
        }
    }

    pub fn delete(&mut self) {
        let before = (
            self.row,
            self.lines.len(),
            self.line().cursor,
            self.line().len_chars(),
        );
        let at_end = self.line().cursor >= self.line().len_chars();
        if at_end && self.row + 1 < self.lines.len() {
            let next = self.lines.remove(self.row + 1);
            self.line_mut().insert_at_cursor(&next.value);
        } else {
            self.line_mut().delete_at_cursor();
        }
        let after = (
            self.row,
            self.lines.len(),
            self.line().cursor,
            self.line().len_chars(),
        );
        if before != after {
            self.follow = true;
        }
    }

    pub fn left(&mut self) {
        let before = self.line().cursor;
        self.line_mut().left();
        if self.line().cursor != before {
            self.follow = true;
        }
    }

    pub fn right(&mut self) {
        let before = self.line().cursor;
        self.line_mut().right();
        if self.line().cursor != before {
            self.follow = true;
        }
    }

    pub fn up(&mut self) {
        let (rows, ri, vcol) = self.visual_pos();
        if ri == 0 {
            return;
        }
        self.follow = true;
        self.move_to_visual_row(&rows, ri - 1, vcol);
    }

    pub fn down(&mut self) {
        let (rows, ri, vcol) = self.visual_pos();
        if ri + 1 >= rows.len() {
            return;
        }
        self.follow = true;
        self.move_to_visual_row(&rows, ri + 1, vcol);
    }

    fn visual_pos(&self) -> VisualPos {
        if self.wrap {
            let tw = self.text_w.max(1);
            let rows = self.wrap_rows(tw);
            let (ri, vcol) = self.cursor_visual(tw);
            (rows, ri, vcol as usize)
        } else {
            let rows = self.nowrap_rows();
            let (ri, vcol) = self.cursor_visual_nowrap();
            (rows, ri, vcol)
        }
    }

    fn move_to_visual_row(&mut self, rows: &[(usize, usize, usize)], target: usize, vcol: usize) {
        let Some((li, s, n)) = rows.get(target).copied() else {
            return;
        };
        let chars: Vec<char> = self.lines[li].value.chars().collect();
        let mut acc = 0usize;
        let mut off = 0usize;
        for k in 0..n.min(chars.len().saturating_sub(s)) {
            let cw = w(&chars[s + k].to_string());
            if vcol < acc + cw.div_ceil(2) {
                off = k;
                break;
            }
            acc += cw;
            off = k + 1;
        }
        self.row = li;
        self.lines[li].set_cursor(s + off);
    }

    #[allow(clippy::wrong_self_convention)]
    pub fn to_first(&mut self) {
        let moved = self.row != 0 || self.line().cursor != 0;
        self.row = 0;
        self.line_mut().cursor_home();
        if moved {
            self.follow = true;
        }
    }

    #[allow(clippy::wrong_self_convention)]
    pub fn to_last(&mut self) {
        let last = self.lines.len() - 1;
        let moved = self.row != last || self.line().cursor != self.lines[last].len_chars();
        self.row = last;
        self.line_mut().cursor_end();
        if moved {
            self.follow = true;
        }
    }

    pub fn insert_char(&mut self, c: char) {
        self.follow = true;
        self.line_mut().insert_at_cursor(&c.to_string());
    }

    pub fn insert_str(&mut self, text: &str) {
        self.follow = true;
        let mut first = true;
        for raw in text.split('\n') {
            let seg = raw.strip_suffix('\r').unwrap_or(raw);
            if !first {
                if self.lines.len() >= MULTI_MAX_LINES {
                    break;
                }
                let rest = self.line_mut().split_at_cursor();
                self.lines.insert(self.row + 1, rest);
                self.row += 1;
            }
            let clean: String = seg.chars().filter(|c| !c.is_control()).collect();
            self.line_mut().insert_at_cursor(&clean);
            first = false;
        }
    }

    #[must_use]
    pub fn wrap_rows(&self, text_w: usize) -> Vec<(usize, usize, usize)> {
        let mut rows = Vec::new();
        for (li, l) in self.lines.iter().enumerate() {
            for (s, n) in wrap_segments(&l.value, text_w.max(1)) {
                rows.push((li, s, n));
            }
        }
        if rows.is_empty() {
            rows.push((0, 0, 0));
        }
        rows
    }

    #[must_use]
    pub fn cursor_visual(&self, text_w: usize) -> (usize, u16) {
        let rows = self.wrap_rows(text_w);
        let cur_line = self.row.min(self.lines.len() - 1);
        let cur_col = self.lines[cur_line].cursor;
        let ri = self.cursor_row_index(&rows, cur_line, cur_col);
        let vcol = match rows.get(ri) {
            Some((_, s, n)) => {
                let (s, n) = (*s, *n);
                let upto = cur_col.min(s + n);
                let pre: String = self.lines[cur_line]
                    .value
                    .chars()
                    .skip(s)
                    .take(upto - s)
                    .collect();
                (w(&pre) as u16).min(text_w.max(1) as u16 - 1)
            }
            None => 0,
        };
        (ri, vcol)
    }

    fn cursor_row_index(
        &self,
        rows: &[(usize, usize, usize)],
        cur_line: usize,
        cur_col: usize,
    ) -> usize {
        let mut first_of_line = None;
        let mut found = None;
        for (ri, (li, s, n)) in rows.iter().enumerate() {
            if *li == cur_line {
                if first_of_line.is_none() {
                    first_of_line = Some(ri);
                }
                if cur_col >= *s && cur_col <= *s + *n {
                    found = Some(ri);
                }
            }
        }
        found
            .or(first_of_line)
            .unwrap_or(rows.len().saturating_sub(1))
    }

    pub fn scroll_follow(&mut self, total_rows: usize, visible: usize, cursor_row: usize) {
        let vis = visible.max(1);
        if cursor_row < self.view {
            self.view = cursor_row;
        }
        if cursor_row >= self.view + vis {
            self.view = cursor_row + 1 - vis;
        }
        let max = total_rows.saturating_sub(vis);
        self.view = self.view.min(max);
    }

    pub fn clamp_view(&mut self, total_rows: usize, visible: usize) {
        let vis = visible.max(1);
        self.view = self.view.min(total_rows.saturating_sub(vis));
    }

    pub fn scroll_by(&mut self, delta: i32) {
        self.follow = false;
        let max = self.max_scroll as i64;
        self.view = (self.view as i64 + delta as i64).clamp(0, max.max(0)) as usize;
    }

    pub fn scroll_to(&mut self, pos: usize) {
        self.follow = false;
        self.view = pos.min(self.max_scroll);
    }

    pub fn scroll_up(&mut self, n: usize) {
        self.scroll_by(-(n as i32));
    }

    pub fn scroll_down(&mut self, n: usize) {
        self.scroll_by(n as i32);
    }

    #[must_use]
    pub fn nowrap_rows(&self) -> Vec<(usize, usize, usize)> {
        self.lines
            .iter()
            .enumerate()
            .map(|(li, l)| (li, 0, l.len_chars()))
            .collect()
    }

    #[must_use]
    pub fn nowrap_content_w(&self) -> usize {
        self.lines.iter().map(|l| w(&l.value)).max().unwrap_or(0)
    }

    #[must_use]
    pub fn cursor_visual_nowrap(&self) -> (usize, usize) {
        let cur = self.row.min(self.lines.len() - 1);
        let pre: String = self.lines[cur]
            .value
            .chars()
            .take(self.lines[cur].cursor)
            .collect();
        (cur, w(&pre))
    }

    pub fn scroll_follow_nowrap(
        &mut self,
        total_rows: usize,
        visible: usize,
        cursor_row: usize,
        text_w: usize,
        cursor_col: usize,
    ) {
        let vis = visible.max(1);
        if cursor_row < self.view {
            self.view = cursor_row;
        }
        if cursor_row >= self.view + vis {
            self.view = cursor_row + 1 - vis;
        }
        let max = total_rows.saturating_sub(vis);
        self.view = self.view.min(max);
        let tw = text_w.max(1);
        if cursor_col < self.view_x {
            self.view_x = cursor_col;
        }
        if cursor_col >= self.view_x + tw {
            self.view_x = cursor_col + 1 - tw;
        }
        self.view_x = self.view_x.min(self.max_scroll_x);
    }

    pub fn scroll_by_x(&mut self, delta: i32) {
        self.follow = false;
        let max = self.max_scroll_x as i64;
        self.view_x = (self.view_x as i64 + delta as i64).clamp(0, max.max(0)) as usize;
    }

    pub fn scroll_x_to(&mut self, pos: usize) {
        self.follow = false;
        self.view_x = pos.min(self.max_scroll_x);
    }

    pub fn click_at_nowrap(&mut self, rel_row: usize, col: u16, x: u16) {
        let ri = self.view + rel_row;
        if ri >= self.lines.len() {
            return;
        }
        self.row = ri;
        let chars: Vec<char> = self.lines[ri].value.chars().collect();
        let base = self.view_x as i64 + col as i64 - x as i64;
        let mut acc = 0i64;
        let mut off = 0usize;
        for (k, c) in chars.iter().enumerate() {
            let cw = w(&c.to_string()) as i64;
            if base < acc + (cw + 1) / 2 {
                off = k;
                break;
            }
            acc += cw;
            off = k + 1;
        }
        self.lines[ri].set_cursor(off);
        self.follow = true;
    }

    pub fn click_at(&mut self, text_w: usize, rel_row: usize, col: u16, x: u16) {
        let rows = self.wrap_rows(text_w);
        let ri = self.view + rel_row;
        let Some((li, s, n)) = rows.get(ri.min(rows.len().saturating_sub(1))).copied() else {
            return;
        };
        self.row = li;
        let val = self.lines[li].value.clone();
        let chars: Vec<char> = val.chars().collect();
        let mut acc = 0u16;
        let mut off = 0usize;
        for k in 0..n.min(chars.len().saturating_sub(s)) {
            let cw = w(&chars[s + k].to_string()) as u16;
            if col < x.saturating_add(acc + cw.div_ceil(2)) {
                off = k;
                break;
            }
            acc += cw;
            off = k + 1;
        }
        self.lines[li].set_cursor(s + off);
        self.follow = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buf_with(lines: &[&str], wrap: bool, text_w: usize) -> MultiLineBuf {
        let mut b = MultiLineBuf::new();
        b.wrap = wrap;
        b.text_w = text_w;
        for (i, l) in lines.iter().enumerate() {
            if i > 0 {
                b.newline();
            }
            b.insert_str(l);
        }
        b
    }

    #[test]
    fn nowrap_up_clamps_to_end_of_short_line() {
        let mut b = buf_with(&["short", "a-very-long-tracker-url"], false, 40);
        b.row = 1;
        b.lines[1].set_cursor(10);
        b.up();
        assert_eq!(b.row, 0);
        assert_eq!(b.lines[0].cursor, 5);
    }

    #[test]
    fn nowrap_down_preserves_column_exactly() {
        let mut b = buf_with(&["abcdef", "xyz"], false, 40);
        b.row = 0;
        b.lines[0].set_cursor(2);
        b.down();
        assert_eq!(b.row, 1);
        assert_eq!(b.lines[1].cursor, 2);
        b.up();
        assert_eq!(b.lines[0].cursor, 2);
    }

    #[test]
    fn nowrap_up_empty_target_line_lands_at_home() {
        let mut b = buf_with(&["abcdef", "", "xyz"], false, 40);
        b.row = 2;
        b.lines[2].set_cursor(1);
        b.up();
        assert_eq!(b.row, 1);
        assert_eq!(b.lines[1].cursor, 0);
    }

    #[test]
    fn nowrap_up_down_wide_char_column() {
        let mut b = buf_with(&["中文", "abc"], false, 40);
        b.lines[1].set_cursor(2);
        b.up();
        assert_eq!(b.lines[0].cursor, 1);
    }

    #[test]
    fn nowrap_at_edges_is_noop() {
        let mut b = buf_with(&["one", "two"], false, 40);
        b.row = 0;
        b.lines[0].set_cursor(1);
        b.up();
        assert_eq!(b.row, 0);
        assert_eq!(b.lines[0].cursor, 1);
        b.row = 1;
        b.down();
        assert_eq!(b.row, 1);
    }

    #[test]
    fn wrap_up_moves_across_wrapped_segment() {
        let mut b = buf_with(&["aaa bbb ccc ddd", "zz"], true, 10);
        b.row = 0;
        b.lines[0].set_cursor(10);
        b.up();
        assert_eq!(b.row, 0);
        assert_eq!(b.lines[0].cursor, 2);
    }

    #[test]
    fn wrap_down_returns_across_wrapped_segment() {
        let mut b = buf_with(&["aaa bbb ccc ddd", "zz"], true, 10);
        b.row = 0;
        b.lines[0].set_cursor(2);
        b.down();
        assert_eq!(b.lines[0].cursor, 10);
    }

    #[test]
    fn wrap_up_from_line_end_lands_at_segment_end() {
        let mut b = buf_with(&["aaa bbb ccc ddd"], true, 10);
        b.lines[0].cursor_end();
        b.up();
        assert_eq!(b.lines[0].cursor, 7);
    }

    #[test]
    fn wrap_down_from_first_segment_to_second_line() {
        let mut b = buf_with(&["aaa bbb ccc ddd", "xyz"], true, 10);
        b.row = 0;
        b.lines[0].set_cursor(3);
        b.down();
        assert_eq!(b.lines[0].cursor, 11);
        b.down();
        assert_eq!(b.row, 1);
        assert_eq!(b.lines[1].cursor, 3);
    }

    #[test]
    fn wrap_single_row_edges_are_noop() {
        let mut b = buf_with(&["only one line"], true, 40);
        b.lines[0].set_cursor(3);
        b.up();
        assert_eq!(b.lines[0].cursor, 3);
        b.down();
        assert_eq!(b.lines[0].cursor, 3);
    }

    #[test]
    fn newline_caps_at_multi_max_lines() {
        let mut b = MultiLineBuf::new();
        for _ in 1..MULTI_MAX_LINES {
            assert!(b.newline());
        }
        assert_eq!(b.lines.len(), MULTI_MAX_LINES);
        assert!(!b.newline(), "达上限后换行被拒绝");
    }

    #[test]
    fn backspace_at_line_start_merges_with_previous() {
        let mut b = buf_with(&["abc", "def"], true, 40);
        b.row = 1;
        b.line_mut().set_cursor(0);
        b.backspace();
        assert_eq!(b.lines.len(), 1);
        assert_eq!(b.lines[0].value, "abcdef");
        assert_eq!(b.lines[0].cursor, 3, "光标落在被合并行首字符处（接缝）");
    }

    #[test]
    fn backspace_merge_cursor_junction_wide_chars() {
        let mut b = buf_with(&["中文", "abc"], false, 40);
        b.row = 1;
        b.line_mut().set_cursor(0);
        b.backspace();
        assert_eq!(b.lines[0].value, "中文abc");
        assert_eq!(b.lines[0].cursor, 2, "接缝 = 上一行字符数（宽字按字符计）");
        b.backspace();
        assert_eq!(b.lines[0].cursor, 1, "继续退格逐字左移");
    }

    #[test]
    fn backspace_merge_empty_previous_line_cursor_at_home() {
        let mut b = buf_with(&["", "xyz"], false, 40);
        b.row = 1;
        b.line_mut().set_cursor(1);
        b.left();
        b.backspace();
        assert_eq!(b.lines.len(), 1);
        assert_eq!(b.lines[0].value, "xyz");
        assert_eq!(b.lines[0].cursor, 0, "上一行为空时接缝 = 行首");
    }

    #[test]
    fn delete_at_line_end_swallows_next_line() {
        let mut b = buf_with(&["abc", "def"], true, 40);
        b.row = 0;
        b.lines[0].cursor_end();
        b.delete();
        assert_eq!(b.lines.len(), 1);
        assert_eq!(b.lines[0].value, "abcdef");
    }

    #[test]
    fn trim_lines_filters_empty_and_trims() {
        let b = buf_with(&["  http://a  ", "", "x"], true, 40);
        assert_eq!(b.trim_lines(), vec!["http://a", "x"]);
        assert!(!b.is_buffer_empty());
        assert!(MultiLineBuf::new().is_buffer_empty(), "单空行 = 空缓冲");
    }

    #[test]
    fn text_roundtrip_preserves_raw_lines() {
        let mut b = MultiLineBuf::new();
        b.set_text("  k1=v1  \n\nk2=v2\n");
        assert_eq!(
            b.text(),
            "  k1=v1  \n\nk2=v2\n",
            "原文逐字保留（空行/空白/尾换行）"
        );
        let mut b = MultiLineBuf::new();
        b.set_text("a=1\nb=2");
        assert_eq!(b.text(), "a=1\nb=2", "多行原文 \\n 连接");
        assert!(MultiLineBuf::new().text().is_empty(), "空缓冲 = 空串");
    }

    #[test]
    fn set_text_prefills_and_keeps_view_at_top() {
        let mut b = MultiLineBuf::new();
        b.set_text("a\nb\nc\nd\ne\nf");
        assert_eq!(b.lines.len(), 6);
        assert_eq!(b.row, 0, "光标落缓冲首（视口与光标一致，不藏光标）");
        assert_eq!(b.lines[0].cursor, 0, "光标列归零");
        assert_eq!(b.view, 0, "视口展示首行（不跟随到底）");
        assert!(!b.follow, "预填不触发跟随回贴");
        b.reset();
        assert!(b.is_buffer_empty() && b.row == 0 && b.view == 0);
    }

    #[test]
    fn noop_edge_moves_do_not_rearm_follow() {
        let mut b = buf_with(&["l1", "l2", "l3", "l4", "l5", "l6", "l7", "l8"], true, 40);
        b.follow = false;
        b.view = 2;
        b.down();
        assert!(
            !b.follow,
            "末行 ↓ 空操作不得重新武装跟随（否则视口被拽回光标）"
        );
        assert_eq!(b.view, 2, "空操作不改变视口");
        b.to_first();
        assert!(b.follow, "Home 真实跳转武装跟随");
        b.follow = false;
        b.up();
        assert!(!b.follow, "首行 ↑ 空操作不武装");
        b.left();
        assert!(!b.follow, "行首 ← 空操作不武装");
        b.backspace();
        assert!(!b.follow, "框首退格（无物可删）不武装");
        b.to_first();
        assert!(!b.follow, "已在框首时 Home 空操作不武装");
        b.to_last();
        assert!(b.follow, "End 真实跳转武装跟随");
        b.follow = false;
        b.to_last();
        assert!(!b.follow, "已在框尾时 End 空操作不武装");
        b.delete();
        assert!(!b.follow, "框尾 Delete（无物可删）不武装");
        b.right();
        assert!(!b.follow, "框尾 → 空操作不武装");
        assert_eq!(b.view, 2, "全程视口未被空操作拽动");
    }

    #[test]
    fn real_cursor_moves_rearm_follow() {
        let mut b = buf_with(&["l1", "l2", "l3", "l4", "l5", "l6", "l7", "l8"], true, 40);
        b.follow = false;
        b.up();
        assert!(b.follow, "真实 ↑ 武装跟随");
        b.follow = false;
        b.down();
        assert!(b.follow, "真实 ↓ 武装跟随");
        b.follow = false;
        b.to_first();
        assert!(b.follow, "End→Home 真实跳转武装跟随");
        b.follow = false;
        b.lines[0].set_cursor(1);
        b.left();
        assert!(b.follow, "真实 ← 武装跟随");
        b.follow = false;
        b.right();
        assert!(b.follow, "真实 → 武装跟随");
        b.follow = false;
        b.lines[0].set_cursor(1);
        b.backspace();
        assert!(b.follow, "真实退格武装跟随");
        b.follow = false;
        b.lines[0].set_cursor(0);
        b.delete();
        assert!(b.follow, "真实删除武装跟随");
        b.follow = false;
        b.to_last();
        assert!(b.follow, "Home→End 真实跳转武装跟随");
    }

    #[test]
    fn scroll_primitives_clamp_and_unlock_follow() {
        let mut b = buf_with(&["a", "b", "c", "d"], true, 40);
        b.max_scroll = 2;
        b.follow = true;
        b.scroll_down(5);
        assert_eq!(b.view, 2, "下滚钳制到 max_scroll");
        assert!(!b.follow, "滚动解除视口跟随");
        b.scroll_up(5);
        assert_eq!(b.view, 0, "上滚钳制到 0");
        b.scroll_to(1);
        assert_eq!(b.view, 1);
        assert!(!b.follow, "绝对定位同样解除跟随");
        let mut t = buf_with(&["long-tracker-url"], false, 8);
        t.max_scroll_x = 7;
        t.scroll_by_x(3);
        assert_eq!(t.view_x, 3);
        t.scroll_by_x(99);
        assert_eq!(t.view_x, 7, "水平滚动钳制 max_scroll_x");
        t.scroll_x_to(2);
        assert_eq!(t.view_x, 2);
    }
    #[test]
    fn click_at_nowrap_out_of_view_rows_is_noop() {
        let mut b = buf_with(&["alpha", "beta"], false, 40);
        b.row = 0;
        b.lines[0].set_cursor(1);
        b.click_at_nowrap(5, 0, 0);
        assert_eq!(b.row, 0, "视区外行点击不改行");
        assert_eq!(b.lines[0].cursor, 1);
    }

    #[test]
    fn click_at_nowrap_lands_on_char_midpoints() {
        let mut b = buf_with(&["abcd"], false, 40);
        b.click_at_nowrap(0, 3, 0);
        assert_eq!(b.row, 0);
        assert_eq!(b.lines[0].cursor, 3, "字符 3 左半点击落字符 3");
        b.click_at_nowrap(0, 0, 0);
        assert_eq!(b.lines[0].cursor, 0);
        b.click_at_nowrap(0, 9, 0);
        assert_eq!(b.lines[0].cursor, 4, "点在文本右侧 → 游标落行尾");
    }

    #[test]
    fn click_at_nowrap_wide_char_halves_and_view_x_offset() {
        let mut b = buf_with(&["中文"], false, 40);
        b.click_at_nowrap(0, 0, 0);
        assert_eq!(b.lines[0].cursor, 0, "宽字符左半起点");
        b.click_at_nowrap(0, 1, 0);
        assert_eq!(b.lines[0].cursor, 1, "宽字符半宽界归右字");
        b.click_at_nowrap(0, 2, 0);
        assert_eq!(b.lines[0].cursor, 1, "第二字左半");
        b.click_at_nowrap(0, 4, 0);
        assert_eq!(b.lines[0].cursor, 2, "点在文本右侧 → 游标落行尾");
        let mut b2 = buf_with(&["abcdef"], false, 40);
        b2.view_x = 2;
        b2.click_at_nowrap(0, 0, 0);
        assert_eq!(b2.lines[0].cursor, 2, "base = view_x + col − x = 2");
        b2.click_at_nowrap(0, 4, 0);
        assert_eq!(b2.lines[0].cursor, 6, "base=6 超行尾 → 游标钳到行尾");
    }

    #[test]
    fn click_at_wrapped_segments_land_line_and_offset() {
        let mut b = buf_with(&["aaa bbb ccc ddd", "zz"], true, 10);
        let rows = b.wrap_rows(10);
        assert!(rows.len() >= 2, "15 字符在宽 10 下至少两段");
        b.click_at(10, 1, 0, 0);
        assert_eq!(b.row, rows[1].0, "点击第 1 视区行落其宿主行");
        assert_eq!(b.lines[b.row].cursor, rows[1].1, "段首 col=0 → 段起始字符");
        b.click_at(10, 0, 0, 0);
        assert_eq!(b.lines[0].cursor, rows[0].1);
        b.click_at(10, 0, 12, 0);
        assert_eq!(
            b.lines[b.row].cursor,
            rows[0].1 + rows[0].2,
            "col 越段尾 → 段尾游标"
        );
    }
}

#[cfg(test)]
mod ml_hard {
    use super::*;

    #[test]
    fn ml_hard_row_clamped_to_last_line_when_out_of_range() {
        let mut buf = MultiLineBuf::new();
        buf.set_text("ab\ncd");
        assert_eq!(buf.lines.len(), 2);
        buf.row = 5;
        assert_eq!(buf.line().value, "cd", "越界 row 经 line() 钳到末行");
        buf.row = 7;
        assert_eq!(
            buf.line_mut().value,
            "cd",
            "越界 row 经 line_mut() 钳到末行"
        );
        buf.row = 5;
        assert_eq!(buf.cursor_visual(10).0, 1, "视觉行锚定钳制后的行");
    }

    #[test]
    fn ml_hard_is_buffer_empty_reflects_content() {
        assert!(MultiLineBuf::new().is_buffer_empty(), "新缓冲为空");
        let mut buf = MultiLineBuf::new();
        buf.set_text("ab");
        assert!(!buf.is_buffer_empty(), "单行有值非空");
        buf.set_text("a\nb");
        assert!(!buf.is_buffer_empty(), "多行非空");
    }

    #[test]
    fn ml_hard_to_first_sets_follow_when_moving() {
        let mut buf = MultiLineBuf::new();
        buf.set_text("ab\ncd");
        buf.row = 1;
        buf.line_mut().cursor_home();
        buf.follow = false;
        buf.to_first();
        assert!(buf.follow, "从非首行回首行 → follow 置位");
        buf.follow = false;
        buf.to_first();
        assert!(!buf.follow, "已在首行首列 → follow 不置位");
    }

    #[test]
    fn ml_hard_to_last_sets_follow_when_moving() {
        let mut buf = MultiLineBuf::new();
        buf.set_text("ab\ncdef");
        buf.row = 1;
        buf.line_mut().set_cursor(2);
        buf.follow = false;
        buf.to_last();
        assert!(buf.follow, "末行未到行尾 → follow 置位");
        buf.follow = false;
        buf.to_last();
        assert!(!buf.follow, "已在末行行尾 → follow 不置位");
    }
}
