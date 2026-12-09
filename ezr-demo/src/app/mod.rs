use std::collections::HashSet;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use ratatui::layout::Rect;

use crate::multiline::MultiLineBuf;
use crate::scrollbar;
use crate::textfield::FieldWin;

pub const ITEM_HEIGHT: u16 = 4;

mod clipboard;
mod cmd;
mod demo;
mod dialog;
mod dialogs;
mod keys;
mod model;
mod mouse;
mod panel;
mod popups;
mod scroll;
mod sim;
mod tasks;

use demo::demo_tasks;
pub use dialog::*;
pub use model::*;
pub use panel::*;
pub use scroll::*;

#[cfg(test)]
pub(crate) use dialogs::{cookies_buf, cookies_joined};

pub const FILTERS: [&str; 2] = ["正在下载", "已完成"];

/// 页签列表视图状态快照（页签切换保留/还原，FR-01-117）：
/// 切走页签时快照「选中任务身份 + 选中索引 + 滚动位置」，切回时尽可能还原——
/// 选中优先按任务身份重新定位（任务仍在该页签即选回原任务，页签内集合位移免疫），
/// 滚动位置原样还原，集合收缩/视口变化由 tick 守卫与 draw_list 自愈夹紧兜底。
#[derive(Clone, Copy)]
pub struct TabListState {
    /// 上次离开页签时选中任务的 id（还原时优先按任务身份定位）
    pub selected_task: Option<u32>,
    /// 上次离开页签时的选中索引（任务不在该页签时兜底）
    pub selected: usize,
    /// 上次离开页签时的滚动位置（首行任务索引）
    pub scroll: usize,
}

pub const MAX_DOWNLOAD_SLOTS: usize = 5;

pub const TASK_LIMIT_DEFAULTS: (u64, u64) = (0, 0);

pub struct App {
    pub tasks: Vec<Task>,

    pub selected: usize,

    last_selected: usize,

    pub scroll: usize,

    pub filter: usize,

    /// 每个过滤页签独立的列表视图状态（切页签保留/还原，FR-01-117）
    pub tab_states: Vec<TabListState>,

    pub speed_hist: Vec<u64>,

    pub bw_t: f64,

    pub up_hist: Vec<u64>,

    pub session_bytes: u64,
    pub rng: Rng,
    pub frame: u64,
    pub quit: bool,
    pub toast: Option<String>,
    toast_until: Option<Instant>,

    pub prefill_seq: u32,
    last_tick: Instant,

    last_speed_tick: Instant,

    pub visible_rows: usize,

    pub list_area: Option<Rect>,

    pub focus: Panel,

    pub help_open: bool,

    pub about_open: bool,

    pub about_pos: Option<(u16, u16)>,

    pub about_drag: Option<(u16, u16)>,

    pub about_area: Option<Rect>,

    pub help_scroll: usize,

    pub help_pos: Option<(u16, u16)>,

    pub help_drag: Option<(u16, u16)>,

    pub help_area: Option<Rect>,

    pub tab_rects: Vec<(Rect, usize)>,

    pub detail_area: Option<Rect>,

    pub conns_scroll: usize,

    pub conns_sel: usize,

    pub conns_area: Option<Rect>,

    pub detail_url_rect: Option<Rect>,

    pub detail_ck_rect: Option<Rect>,

    pub detail_fail_rect: Option<Rect>,

    pub detail_save_rect: Option<Rect>,

    pub detail_val_rects: Vec<(Rect, DetailField)>,

    pub pointer: Option<(u16, u16)>,

    pub visible_conns_rows: usize,

    conns_scroll_for: usize,

    pub conns_hscroll: usize,

    pub conns_max_hscroll: usize,

    pub list_sb: Option<scrollbar::Bar>,

    pub conns_v_sb: Option<scrollbar::Bar>,

    pub conns_h_sb: Option<scrollbar::Bar>,

    pub pieces_sb: Option<scrollbar::Bar>,

    pub trackers_sb: Option<scrollbar::Bar>,

    pub help_sb: Option<scrollbar::Bar>,

    pub pieces_max_scroll: usize,

    pub trackers_max_scroll: usize,

    pub help_max_scroll: usize,

    pub sb_drag: Option<(SbKey, usize)>,

    pub sb_hold: Option<SbHold>,

    pub sb_pressed: Option<(SbKey, scrollbar::Arrow)>,

    pub sb_flash: Option<(SbKey, scrollbar::Arrow, Instant)>,

    pub show_panes: bool,

    pub pieces_open: bool,

    pub trackers_open: bool,

    pub trackers_area: Option<Rect>,

    pub trackers_pos: Option<(u16, u16)>,

    pub trackers_drag: Option<(u16, u16)>,

    pub trackers_scroll: usize,

    pub pieces_scroll: usize,

    pub pieces_follow: bool,

    pub pieces_area: Option<Rect>,

    pub pieces_pos: Option<(u16, u16)>,

    pub pieces_drag: Option<(u16, u16)>,

    pub val_open: bool,

    pub val_field: DetailField,

    pub val_title: String,

    pub val_text: String,

    pub val_scroll: usize,

    pub val_max_scroll: usize,

    pub val_area: Option<Rect>,

    pub val_pos: Option<(u16, u16)>,

    pub val_drag: Option<(u16, u16)>,

    pub val_sb: Option<scrollbar::Bar>,

    pub popup_close_rect: Option<Rect>,

    pub x_press: bool,

    pub dialog: Option<Dialog>,

    pub dialog_pos: Option<(u16, u16)>,

    pub dialog_drag: Option<(u16, u16)>,

    pub dialog_drag_moved: bool,

    pub dialog_area: Option<Rect>,

    pub dlg_btn_rects: Vec<(Rect, usize)>,

    pub dlg_field_rects: Vec<(Rect, usize)>,

    pub dlg_field_wins: Vec<Option<FieldWin>>,

    pub dlg_cursor_screen: Option<(u16, u16)>,

    pub dlg_ck_rects: Vec<(Rect, usize)>,

    pub dlg_proxy_rects: Vec<(Rect, usize)>,

    /// （仅 BT 对话框）文件树可点击行热区（行号 = 可见行下标）
    pub dlg_btfile_rects: Vec<(Rect, usize)>,

    /// （仅 BT 对话框）文件列表框标题 [全选]/[全不选] 按钮热区（0=全选 1=全不选）
    pub dlg_btbtn_rects: Vec<(Rect, usize)>,

    /// （仅 BT 对话框）文件列表滚动条几何（拖拽/点击轨道）
    pub dlg_bt_sb: Option<scrollbar::Bar>,

    /// （仅 BT 对话框）文件列表内容区（滚轮滚动判定 + 行高）
    pub dlg_bt_area: Option<Rect>,

    /// （仅 BT 对话框）文件列表可视行数（滚轮/翻页步长）
    pub dlg_bt_visible: usize,

    /// （仅 BT 对话框）trackers 输入框垂直滚动条几何（拖拽/点击轨道）
    pub dlg_cookies_sb: Option<scrollbar::Bar>,

    /// HTTP 对话框 Cookies 输入盒内容区热区（点击定位光标/滚轮滚动命中，FR-01-120）
    pub dlg_cookies_area: Option<Rect>,

    pub dlg_trackers_sb: Option<scrollbar::Bar>,

    /// （仅 BT 对话框）trackers 输入框水平滚动条几何（拖拽/点击轨道/箭头）
    pub dlg_trackers_h_sb: Option<scrollbar::Bar>,

    /// （仅 BT 对话框）trackers 输入框内容区（点击定位光标 / 滚轮滚动）
    pub dlg_trackers_area: Option<Rect>,

    /// 命令窗口（A 唤起）：多行文本框 + 确定按钮
    pub cmd_open: bool,

    /// 命令窗口多行文本缓冲（可复用 MultiLineBuf：逻辑行×TextInput + 光标行 + 视口）
    pub cmd: MultiLineBuf,

    /// 命令窗口焦点：0 = 文本框，1 = 确定按钮
    pub cmd_focus: usize,

    pub cmd_pos: Option<(u16, u16)>,

    pub cmd_drag: Option<(u16, u16)>,

    pub cmd_drag_moved: bool,

    pub cmd_area: Option<Rect>,

    /// 命令窗口文本框内容区（点击定位光标 / 滚轮滚动；不含滚动条列）
    pub cmd_text_area: Option<Rect>,

    /// 命令窗口文本区滚动条几何（拖拽/点击轨道）
    pub cmd_sb: Option<scrollbar::Bar>,

    /// 命令窗口确定按钮热区
    pub cmd_btn_rect: Option<Rect>,

    pub err_open: bool,

    pub err_msg: String,

    pub err_pos: Option<(u16, u16)>,

    pub err_drag: Option<(u16, u16)>,

    pub err_area: Option<Rect>,

    pub err_btn_rect: Option<Rect>,

    /// 命令窗口光标屏幕位（渲染层发布，draw 收口 set_cursor_position）
    pub cmd_cursor_screen: Option<(u16, u16)>,

    pub footer_cmd_rects: Vec<(Rect, usize)>,

    pub footer_press: Option<usize>,

    pub footer_flash: Option<(usize, Instant)>,

    pub proxy_options: Vec<ProxyChoice>,

    pub proxy_labels: Vec<String>,

    pub default_proxy_sel: usize,

    clipboard: Option<arboard::Clipboard>,

    pub sim_sidecars: HashSet<(String, String)>,
}

impl App {
    pub fn new() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E3779B97F4A7C15);

        let mut proxy_options = vec![ProxyChoice::Direct];
        let mut proxy_labels = vec!["直连".to_string()];
        for (name, kind) in demo_proxies() {
            proxy_options.push(ProxyChoice::Named(name.to_string()));
            proxy_labels.push(format!("{}（{}）", name, kind));
        }
        App {
            tasks: demo_tasks(),
            selected: 0,
            last_selected: 0,
            scroll: 0,
            filter: 0,
            tab_states: (0..FILTERS.len())
                .map(|_| TabListState {
                    selected_task: None,
                    selected: 0,
                    scroll: 0,
                })
                .collect(),

            speed_hist: Vec::new(),
            bw_t: 0.0,
            up_hist: Vec::new(),
            session_bytes: 0,
            rng: Rng::new(seed),
            frame: 0,
            quit: false,
            help_open: false,
            about_open: false,
            about_pos: None,
            about_drag: None,
            about_area: None,
            help_scroll: 0,
            help_pos: None,
            help_drag: None,
            help_area: None,
            tab_rects: Vec::new(),
            detail_area: None,
            toast: Some("EZR Downloader Demo 就绪 · 数据为模拟数据".to_string()),
            toast_until: Some(Instant::now() + Duration::from_secs(4)),
            prefill_seq: 100,
            sim_sidecars: HashSet::new(),
            last_tick: Instant::now(),
            last_speed_tick: Instant::now(),
            visible_rows: 6,
            list_area: None,
            focus: Panel::List,
            conns_scroll: 0,
            conns_sel: 0,
            conns_area: None,
            detail_url_rect: None,
            detail_ck_rect: None,
            detail_fail_rect: None,
            detail_save_rect: None,
            detail_val_rects: Vec::new(),
            pointer: None,
            visible_conns_rows: 8,
            conns_scroll_for: 0,
            conns_hscroll: 0,
            conns_max_hscroll: 0,
            list_sb: None,
            conns_v_sb: None,
            conns_h_sb: None,
            pieces_sb: None,
            trackers_sb: None,
            help_sb: None,
            pieces_max_scroll: 0,
            trackers_max_scroll: 0,
            help_max_scroll: 0,
            sb_drag: None,
            sb_hold: None,
            sb_pressed: None,
            sb_flash: None,
            show_panes: true,
            pieces_open: false,
            trackers_open: false,
            trackers_area: None,
            trackers_pos: None,
            trackers_drag: None,
            trackers_scroll: 0,
            pieces_scroll: 0,
            pieces_follow: false,
            pieces_area: None,
            pieces_pos: None,
            pieces_drag: None,
            val_open: false,
            popup_close_rect: None,
            x_press: false,
            val_field: DetailField::Url,
            val_title: String::new(),
            val_text: String::new(),
            val_scroll: 0,
            val_max_scroll: 0,
            val_area: None,
            val_pos: None,
            val_drag: None,
            val_sb: None,
            dialog: None,
            dialog_pos: None,
            dialog_drag: None,
            dialog_drag_moved: false,
            dialog_area: None,
            dlg_btn_rects: Vec::new(),
            dlg_field_rects: Vec::new(),
            dlg_field_wins: Vec::new(),
            dlg_cursor_screen: None,
            dlg_ck_rects: Vec::new(),
            dlg_proxy_rects: Vec::new(),
            dlg_btfile_rects: Vec::new(),
            dlg_btbtn_rects: Vec::new(),
            dlg_bt_sb: None,
            dlg_bt_area: None,
            dlg_bt_visible: 0,
            dlg_cookies_sb: None,
            dlg_cookies_area: None,
            dlg_trackers_sb: None,
            dlg_trackers_h_sb: None,
            dlg_trackers_area: None,
            cmd_open: false,
            cmd: MultiLineBuf::new(),
            cmd_focus: 0,
            cmd_pos: None,
            cmd_drag: None,
            cmd_drag_moved: false,
            cmd_area: None,
            cmd_text_area: None,
            cmd_sb: None,
            cmd_btn_rect: None,
            err_open: false,
            err_msg: String::new(),
            err_pos: None,
            err_drag: None,
            err_area: None,
            err_btn_rect: None,
            cmd_cursor_screen: None,
            footer_cmd_rects: Vec::new(),
            footer_press: None,
            footer_flash: None,
            proxy_options,
            proxy_labels,
            default_proxy_sel: 0,
            clipboard: None,
        }
    }

    pub fn used_slots(&self) -> usize {
        self.tasks
            .iter()
            .filter(|t| match t.state {
                TaskState::Downloading => true,

                TaskState::Failed => t.retry_in.is_some(),
                TaskState::Queued => t.has_slot,
                _ => false,
            })
            .count()
    }

    pub fn queue_pos_of(&self, task_id: u32) -> Option<usize> {
        let mut pos = 0;
        for t in &self.tasks {
            if t.state == TaskState::Queued && !t.has_slot {
                pos += 1;
                if t.id == task_id {
                    return Some(pos);
                }
            }
        }
        None
    }

    fn enforce_slots(&mut self) {
        for t in self.tasks.iter_mut() {
            match t.state {
                TaskState::Downloading => t.has_slot = true,
                TaskState::Failed => t.has_slot = t.retry_in.is_some(),
                TaskState::Queued => {}
                _ => t.has_slot = false,
            }
        }
        let mut used = self.used_slots();
        if used >= MAX_DOWNLOAD_SLOTS {
            return;
        }
        for t in self.tasks.iter_mut() {
            if used >= MAX_DOWNLOAD_SLOTS {
                break;
            }
            if t.state == TaskState::Queued && !t.has_slot {
                t.has_slot = true;
                used += 1;
            }
        }
    }

    pub fn filtered(&self) -> Vec<usize> {
        self.tasks
            .iter()
            .enumerate()
            .filter(|(_, t)| match self.filter {
                1 => t.state.is_done(),
                _ => !t.state.is_done(),
            })
            .map(|(i, _)| i)
            .collect()
    }

    pub fn sel_idx(&self) -> Option<usize> {
        self.filtered().get(self.selected).copied()
    }

    pub fn sel_task(&self) -> Option<&Task> {
        self.sel_idx().and_then(|i| self.tasks.get(i))
    }

    fn set_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some(msg.into());
        self.toast_until = Some(Instant::now() + Duration::from_secs(3));
    }

    fn move_sel(&mut self, delta: i32) {
        let flen = self.filtered().len();
        if flen == 0 {
            return;
        }
        let cur = self.selected as i32;
        self.selected = cur.saturating_add(delta).clamp(0, flen as i32 - 1) as usize;

        self.scroll_to_selection();
    }

    pub(crate) fn cycle_filter(&mut self, delta: i32) {
        let n = FILTERS.len() as i32;
        let next = ((self.filter as i32 + delta).rem_euclid(n)) as usize;
        self.set_filter(next);
    }

    /// 切换过滤页签统一入口（键盘 ]/[ 循环、鼠标点击页签、添加任务跳回，FR-01-117）：
    /// ①快照当前页签列表状态（选中任务身份 + 选中索引 + 滚动位置）；
    /// ②还原目标页签快照——选中优先按任务身份重新定位（任务仍在该页签即选回
    ///   原任务，页签内集合位移/收缩免疫），否则回退快照索引并夹紧；
    ///   滚动位置原样还原（「尽可能还原」，集合收缩/视口变化由 tick 守卫与
    ///   draw_list 自愈夹紧兜底）；空页签复位 0/0；
    /// ③同步 last_selected 抑制 tick 视口跟随，保证还原的滚动位置不被
    ///   吸附回选中窗口（滚轮「只移视口不动选中」留下的选中离屏态也按原样还原）。
    pub(crate) fn set_filter(&mut self, idx: usize) {
        if idx >= FILTERS.len() || idx == self.filter {
            return;
        }
        self.tab_states[self.filter] = TabListState {
            selected_task: self.sel_task().map(|t| t.id),
            selected: self.selected,
            scroll: self.scroll,
        };
        self.filter = idx;
        let saved = self.tab_states[idx];
        self.selected = saved.selected;
        self.scroll = saved.scroll;
        let idxs = self.filtered();
        if idxs.is_empty() {
            self.selected = 0;
            self.scroll = 0;
            self.last_selected = 0;
            return;
        }
        if let Some(tid) = saved.selected_task {
            if let Some(pos) = idxs.iter().position(|&ti| self.tasks[ti].id == tid) {
                self.selected = pos;
            }
        }
        self.selected = self.selected.min(idxs.len() - 1);
        self.last_selected = self.selected;
    }

    pub(crate) fn scroll_to_selection(&mut self) {
        let vis = self.visible_rows.max(1);
        if self.scroll > self.selected {
            self.scroll = self.selected;
        }
        if self.selected >= self.scroll + vis {
            self.scroll = self.selected + 1 - vis;
        }
    }

    pub fn move_task(&mut self, delta: i32) {
        let fl = self.filtered();
        if fl.is_empty() {
            return;
        }
        let new = self.selected as i32 + delta;
        if new < 0 {
            self.set_toast("已在顶部");
            return;
        }
        if new >= fl.len() as i32 {
            self.set_toast("已在底部");
            return;
        }
        let new = new as usize;
        let (a, b) = (fl[self.selected], fl[new]);
        if a != b {
            self.tasks.swap(a, b);
        }
        self.selected = new;
        let name = self.tasks[fl[new]].name.clone();
        self.set_toast(format!(
            "{} 任务: {}",
            if delta < 0 {
                "↑ 已上移"
            } else {
                "↓ 已下移"
            },
            name
        ));
    }
}
impl App {
    pub fn active_conn_map(&self) -> Vec<usize> {
        self.sel_task()
            .filter(|t| t.state.shows_conns())
            .map(|t| {
                t.connections
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.is_active())
                    .map(|(i, _)| i)
                    .collect()
            })
            .unwrap_or_default()
    }

    fn conn_count(&self) -> usize {
        self.active_conn_map().len()
    }
}
