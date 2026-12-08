use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

use super::text::{fmt_eta, fmt_size, fmt_speed, fold_name_dots, plain_bar, w};
use super::{state_color, ACCENT, DIM, FG, GREEN, MAGENTA, RED, YELLOW};
use crate::model::{FailKind, Task, TaskState};

pub(super) fn task_lines(
    t: &Task,
    sel: bool,
    width: usize,
    queue_pos: usize,
    anim: u64,
) -> Vec<Line<'static>> {
    let width = width.max(20);
    let state_c = state_color(t.state);
    vec![
        Line::from(title_row(t, sel, width)),
        Line::from(progress_row(t, width, state_c, anim)),
        Line::from(stat_row(t, queue_pos)),
        Line::from(vec![Span::raw("")]),
    ]
}

/// 列表百分比：未收满一律地板到 0.1%（99.96% 四舍五入会显示成 100.0%，
/// 伴随尾部传输被读作「100% 后还在继续下载」）；收满即精确 100.0%。
fn display_percent(t: &Task) -> f64 {
    if t.downloaded < t.total {
        (t.progress() * 1000.0).floor() / 10.0
    } else {
        t.progress() * 100.0
    }
}

fn title_row(t: &Task, sel: bool, width: usize) -> Vec<Span<'static>> {
    let state_c = state_color(t.state);
    let known = t.size_known();
    let pct_txt = if known {
        format!("{:>5.1}%", display_percent(t))
    } else {
        "    ?%".to_string()
    };
    let proto_badge = format!("[{}]", t.protocol.label());
    let state_badge = format!("[{}]", t.state.label());
    // 任务行标题尺寸项（FR-02-38 v1.18 立项 / v1.19 全类型扩面）：
    // 尺寸已知即在「[状态]」徽标后单空格显示 <总字节>，明细统计行
    // 尺寸项整项退役；尺寸未知不显示，无伪造总字节。
    let title_size = title_size_txt(t);
    let cursor_w = 2usize;
    let badges_w = w(&proto_badge) + 1 + w(&state_badge) + w(&title_size);
    let pct_w = w(&pct_txt);
    // 预留 2 列：1 列名称与徽标间隔 + 1 列徽标/尺寸与右端百分比最小间隔。
    let name_budget = width
        .saturating_sub(cursor_w + badges_w + pct_w + 2)
        .clamp(8, 64)
        .min(32);
    let name_txt = fold_name_dots(&t.name, name_budget);
    let used = cursor_w + w(&name_txt) + 1 + badges_w;
    let pad = width.saturating_sub(used + pct_w);

    let l1 = vec![
        Span::styled(
            if sel { "▌ " } else { "  " }.to_string(),
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            name_txt,
            if sel {
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(FG)
            },
        ),
        Span::raw(" "),
        Span::styled(proto_badge, Style::default().fg(YELLOW)),
        Span::raw(" "),
        Span::styled(state_badge, Style::default().fg(state_c)),
        Span::styled(title_size, Style::default().fg(FG)),
        Span::raw(" ".repeat(pad)),
        Span::styled(
            pct_txt,
            Style::default().fg(state_c).add_modifier(Modifier::BOLD),
        ),
    ];
    l1
}

/// 任务行标题尺寸项：所有协议/所有状态下，尺寸已知即在状态徽标后显示
/// <总字节>（FR-02-38 v1.19 全类型/全状态；FR-01-116 size_known 语义）。
/// 尺寸未知时不显示，避免伪造的 0 B。
pub(super) fn title_size_txt(t: &Task) -> String {
    if t.size_known() {
        format!(" {}", fmt_size(t.total))
    } else {
        String::new()
    }
}

/// 分享率文本（FR-02-38，qBt realRatio 同源，D74⑦）：数值口径单源
/// `Task::share_ratio_value`（1% 兜底、∞、0.00 三边界），此处仅做两位小数格式化。
fn share_ratio_text(t: &Task) -> String {
    let v = t.share_ratio_value();
    if v.is_infinite() {
        "∞".to_string()
    } else {
        format!("{v:.2}")
    }
}

/// 「 SR <分享率>」项（D74④/D77①）：单空格衔接宿主项（<x1(x2)/y1(y2)>/<健康度>），
/// 异于行内其他数据项双空格；「SR」标签 DIM，数字 MAGENTA（粉红，操作者钦定）。
fn share_spans(t: &Task) -> Vec<Span<'static>> {
    vec![
        Span::styled(" SR".to_string(), Style::default().fg(DIM)),
        Span::styled(
            format!(" {}", share_ratio_text(t)),
            Style::default().fg(MAGENTA),
        ),
    ]
}

pub(super) fn sp_txt(t: &Task) -> String {
    let seeds = match t.tracker_seeds {
        Some(x2) => format!("{}({})", t.seeders, x2),
        None => t.seeders.to_string(),
    };
    let peers = match t.tracker_peers {
        Some(y2) => format!("{}({})", t.peers, y2),
        None => t.peers.to_string(),
    };
    format!("{}/{}", seeds, peers)
}

/// 进度条行 = 2 列前导 + bar(width-4)，**行尾恒无任何内容**（操作者 bug 轮
/// 指令：校验中/后期处理中行尾提示文字与行宽预算不符——提示溢出仅露 2 列，
/// SHA-512 任务恰显 `SH`——整臂退役；校验/后期状态由行 1 状态徽标承载）。
fn progress_row(t: &Task, width: usize, state_c: Color, anim: u64) -> Vec<Span<'static>> {
    let bar_w = width.saturating_sub(4);
    let mut l2 = vec![Span::raw("  ")];
    if !t.size_known() && t.state == TaskState::Downloading {
        l2.extend(super::text::marquee_bar(bar_w, anim, state_c));
    } else if t.size_known() {
        l2.extend(plain_bar(bar_w, t.progress(), state_c));
    } else {
        l2.extend(plain_bar(bar_w, 0.0, state_c));
    }
    l2
}

fn dl_speed_head(t: &Task, downloading: bool) -> Vec<Span<'static>> {
    if downloading {
        vec![Span::styled(
            format!("↓ {}", fmt_speed(t.speed)),
            Style::default().fg(ACCENT),
        )]
    } else {
        rest_dash_speed()
    }
}

fn rest_dash_speed() -> Vec<Span<'static>> {
    vec![Span::raw("↓ "), Span::styled("-", Style::default().fg(DIM))]
}

fn remaining_tail(t: &Task, downloading: bool) -> Vec<Span<'static>> {
    // 零速 dash 臂（FR-02-38 v1.23/D108，显示层口径）：下载中且速度项
    // 显示为 "0 B/s"（速度恰 0 与微小速度取整显示为 0 同臂）→ LT 显 "-"，
    // 不再给出不可信的预估时长（剩余 ÷ 速度在速度趋零时发散，原速度
    // 恰 0 的 "--:--" 形态与微小速度的巨大时长形态退役）；正常速度 LT
    // 时长不变，dash 臂不粘滞。
    if downloading && t.size_known() && fmt_speed(t.speed) != "0 B/s" {
        vec![Span::styled(
            format!("  LT {}", fmt_eta(t.eta_secs())),
            Style::default().fg(DIM),
        )]
    } else {
        vec![
            Span::raw("  LT "),
            Span::styled("-", Style::default().fg(DIM)),
        ]
    }
}

fn stat_row(t: &Task, queue_pos: usize) -> Vec<Span<'static>> {
    match t.state {
        TaskState::Failed => stat_failed(t),
        TaskState::Queued => stat_queued(t, queue_pos),
        TaskState::Completed => stat_completed(t),
        TaskState::Seeding => stat_seeding(t),
        _ => {
            if t.protocol.is_bt() {
                stat_bt_rest(t)
            } else {
                stat_http_rest(t)
            }
        }
    }
}

/// 失败统计行：重试计数 · 倒计时（尾随尺寸对已上移退役，FR-02-38 v1.19）。
fn stat_failed(t: &Task) -> Vec<Span<'static>> {
    let mut l3: Vec<Span<'static>> = vec![Span::raw("  ")];
    let retry = format!("重试 {}/{}", t.retries, t.max_retries);
    let countdown = match t.retry_in {
        Some(s) => format!("{}s 后重试", s.ceil() as u64),
        None => match t.fail_kind {
            Some(FailKind::Fatal) | Some(FailKind::Verify) => "不自动重试".to_string(),
            _ if t.retries >= t.max_retries => "已达上限".to_string(),
            _ => "不自动重试".to_string(),
        },
    };
    l3.push(Span::styled(retry, Style::default().fg(RED)));
    l3.push(Span::styled(" · ", Style::default().fg(RED)));
    l3.push(Span::styled(countdown, Style::default().fg(RED)));
    l3
}

/// 等待统计行：槽位/排队话术（尾随尺寸对已上移退役，FR-02-38 v1.19）。
fn stat_queued(t: &Task, queue_pos: usize) -> Vec<Span<'static>> {
    let mut l3: Vec<Span<'static>> = vec![Span::raw("  ")];
    if t.has_slot {
        l3.push(Span::styled(
            "已获得下载槽位 · 即将开始".to_string(),
            Style::default().fg(YELLOW),
        ));
    } else if queue_pos > 0 {
        l3.push(Span::styled(
            format!("排队第 {} 位 · 等待空闲下载槽位", queue_pos),
            Style::default().fg(YELLOW),
        ));
    }
    l3
}

/// 已完成统计行：校验结论（尾随 ` · total` 已上移退役，FR-02-38 v1.19）。
fn stat_completed(t: &Task) -> Vec<Span<'static>> {
    let mut l3: Vec<Span<'static>> = vec![Span::raw("  ")];
    match (&t.checksum, t.verify_ok) {
        (Some(ck), Some(true)) => l3.push(Span::styled(
            format!("{} 校验成功", ck.algo),
            Style::default().fg(GREEN),
        )),
        (Some(ck), Some(false)) => l3.push(Span::styled(
            format!("{} 校验失败", ck.algo),
            Style::default().fg(RED),
        )),
        _ => l3.push(Span::styled("无校验".to_string(), Style::default().fg(DIM))),
    }
    l3
}

/// 做种统计行（FR-02-09 ② / FR-02-38 v1.20/v1.21）：
/// `↑ <上传速度>  <x1(x2)/y1(y2)>/<健康度> SR <分享率>`；已上传对与剩余做种项均退役。
fn stat_seeding(t: &Task) -> Vec<Span<'static>> {
    let mut l3: Vec<Span<'static>> = vec![Span::raw("  ")];
    l3.push(Span::styled(
        format!("↑ {}", fmt_speed(t.upload_speed)),
        Style::default().fg(MAGENTA),
    ));
    l3.push(Span::styled(
        format!("  {}/{:.3}", sp_txt(t), t.availability),
        Style::default().fg(MAGENTA),
    ));
    l3.extend(share_spans(t));
    l3
}

/// BT 其余状态统计行（下载中/校验中/后期处理/已暂停；FR-02-37/38）：
/// 下载臂 `↓ <速度> ↑ <上传>  <x1(x2)/y1(y2)>/<健康度> SR <r>  LT <eta>`；
/// 非下载臂速度/健康度逐位 dash（`-/-/-`），分享率照常显示（D74⑤ 其余两臂）。
fn stat_bt_rest(t: &Task) -> Vec<Span<'static>> {
    let downloading = t.state == TaskState::Downloading;
    let mut l3: Vec<Span<'static>> = vec![Span::raw("  ")];
    l3.extend(dl_speed_head(t, downloading));
    if downloading {
        l3.push(Span::styled(
            format!(" ↑ {}", fmt_speed(t.upload_speed)),
            Style::default().fg(MAGENTA),
        ));
        l3.push(Span::styled(
            format!("  {}/{:.3}", sp_txt(t), t.availability),
            Style::default().fg(FG),
        ));
    } else {
        l3.push(Span::raw(" ↑ "));
        l3.push(Span::styled("-", Style::default().fg(DIM)));
        l3.push(Span::raw("  -/-/-"));
    }
    l3.extend(share_spans(t));
    l3.extend(remaining_tail(t, downloading));
    l3
}

/// HTTP(S) 统计行（尺寸对 `x/y` 与未知尺寸 `? B` 形态已上移退役，v1.49）。
fn stat_http_rest(t: &Task) -> Vec<Span<'static>> {
    let downloading = t.state == TaskState::Downloading;
    let mut l3: Vec<Span<'static>> = vec![Span::raw("  ")];
    l3.extend(dl_speed_head(t, downloading));
    l3.extend(remaining_tail(t, downloading));
    l3
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Checksum, Protocol};

    fn mk(state: TaskState, bt: bool) -> Task {
        let mut t = Task::new_queued(
            1,
            "sample.bin".to_string(),
            if bt { Protocol::Bt } else { Protocol::Http },
            "http://example.com/sample.bin".to_string(),
            "/tmp".to_string(),
            4,
            3,
            None,
            crate::model::config::ProxyChoice::Direct,
            0,
        );
        t.state = state;
        t.total = 3_000_000;
        t.downloaded = 1_000_000;
        t.probed = true;
        t
    }

    fn text_of(spans: &[Span<'static>]) -> String {
        spans.iter().map(|s| s.content.as_ref()).collect()
    }

    #[test]
    fn title_row_shows_cursor_badges_and_percent() {
        let t = mk(TaskState::Downloading, false);
        let row = title_row(&t, true, 60);
        let s = text_of(&row);
        assert!(s.contains("▌"), "选中光标");
        assert!(s.contains("sample.bin"));
        assert!(s.contains("[HTTP]"));
        assert!(s.contains("33.3%"), "百分比: {s}");
        let row = title_row(&t, false, 60);
        assert!(text_of(&row).starts_with("  "));
    }

    #[test]
    fn percent_floors_below_full_and_shows_exact_at_full() {
        let mut t = mk(TaskState::Downloading, false);
        t.total = 1_000_000;
        t.downloaded = 999_600;
        let s = text_of(&title_row(&t, false, 80));
        assert!(s.contains("99.9%"), "99.96% 应地板到 99.9%: {s}");
        assert!(!s.contains("100.0%"), "未收满不得显示 100.0%: {s}");
        t.downloaded = 1_000_000;
        let s = text_of(&title_row(&t, false, 80));
        assert!(s.contains("100.0%"), "收满即 100.0%: {s}");
        let mut t2 = mk(TaskState::Paused, false);
        t2.total = 1_000_000;
        t2.downloaded = 999_600;
        let s = text_of(&title_row(&t2, false, 80));
        assert!(!s.contains("100.0%"), "暂停未收满同样不得显示 100.0%: {s}");
    }

    #[test]
    fn title_size_after_state_badge_all_types_all_states() {
        // FR-02-38 v1.19：全类型/全状态，尺寸已知任务行「[状态]」徽标后
        // 单空格显示 <总字节>；未知尺寸不显示。
        for bt in [true, false] {
            for st in [
                TaskState::Downloading,
                TaskState::Seeding,
                TaskState::Completed,
                TaskState::Failed,
                TaskState::Queued,
                TaskState::Paused,
                TaskState::Verifying,
            ] {
                let t = mk(st, bt);
                let s = text_of(&title_row(&t, false, 80));
                let want = format!("[{}] 3.0 MB", st.label());
                assert!(s.contains(&want), "{st:?} bt={bt} 徽标后总字节: {s}");
            }
        }
        let t = mk_streaming(TaskState::Downloading);
        let s = text_of(&title_row(&t, false, 80));
        assert!(s.contains("?%"), "未知尺寸 ?% 保留: {s}");
        assert!(!s.contains("3.0 MB"), "未知尺寸不显示总字节: {s}");
    }

    #[test]
    fn progress_row_tail_always_empty() {
        // 操作者 bug 轮指令：进度条行尾不出现任何内容——校验中/后期处理中
        // 行尾提示溢出恰露 2 列（SHA-512 → `SH`），整臂退役。
        for st in [
            TaskState::Verifying,
            TaskState::PostProcessing,
            TaskState::Downloading,
            TaskState::Failed,
            TaskState::Completed,
        ] {
            let mut t = mk(st, false);
            t.checksum = Some(Checksum {
                algo: "SHA-512",
                value: "ab".repeat(64),
            });
            let row = progress_row(&t, 60, state_color(t.state), 0);
            let s = text_of(&row);
            assert!(!s.contains("分块校验"), "{st:?} 行尾无校验提示: {s}");
            assert!(!s.contains("后期处理中"), "{st:?} 行尾无后期提示: {s}");
            assert!(!s.contains("SH"), "{st:?} 行尾无算法名溢出: {s}");
            let total: usize = row.iter().map(|sp| w(sp.content.as_ref())).sum();
            assert_eq!(total, 58, "{st:?} 行宽恒 = 2 前导 + bar(56)，行尾无内容");
        }
    }

    #[test]
    fn progress_row_tail_empty_at_narrow_width() {
        // 窄宽度下同样成立：行宽恒 = 2 前导 + bar(width-4)，无溢出内容。
        for width in [20usize, 24, 31, 40] {
            let t = mk(TaskState::Verifying, false);
            let row = progress_row(&t, width, state_color(t.state), 0);
            let total: usize = row.iter().map(|sp| w(sp.content.as_ref())).sum();
            assert_eq!(total, width - 2, "width={width} 行尾无内容");
            let s = text_of(&row);
            assert!(!s.contains("SHA"), "width={width} 无算法名: {s}");
        }
    }

    fn mk_streaming(state: TaskState) -> Task {
        let mut t = mk(state, false);
        t.resumable = false;
        t
    }

    #[test]
    fn unknown_size_shows_question_percent() {
        let t = mk_streaming(TaskState::Downloading);
        let s = text_of(&title_row(&t, false, 60));
        assert!(s.contains("?%"), "未知大小 ?%: {s}");
        assert!(!s.contains("33.3%"), "不显示数值百分比: {s}");
        assert_eq!(w("    ?%"), w(&format!("{:>5.1}%", 33.3)));
        let t2 = mk(TaskState::Downloading, false);
        assert!(text_of(&title_row(&t2, false, 60)).contains("33.3%"));
    }

    #[test]
    fn unknown_size_marquee_when_downloading_else_empty_track() {
        let t = mk_streaming(TaskState::Downloading);
        let a0 = text_of(&progress_row(&t, 60, state_color(t.state), 4));
        let a5 = text_of(&progress_row(&t, 60, state_color(t.state), 9));
        assert!(a0.contains('█'), "下载中走马灯色块: {a0}");
        assert_ne!(a0, a5, "滑块随帧移动");
        for st in [TaskState::Paused, TaskState::Queued, TaskState::Failed] {
            let t = mk_streaming(st);
            let s = text_of(&progress_row(&t, 60, state_color(t.state), 3));
            assert!(!s.contains('█'), "{st:?} 空轨道无色块: {s}");
            assert!(s.contains('░'), "{st:?} 空轨道 ░: {s}");
        }
        let t2 = mk(TaskState::Downloading, false);
        assert!(text_of(&progress_row(&t2, 60, state_color(t.state), 0)).contains('█'));
    }

    #[test]
    fn unknown_size_stat_rows_and_eta_dash() {
        let mut t = mk_streaming(TaskState::Downloading);
        t.speed = 1000.0;
        let s = text_of(&stat_http_rest(&t));
        assert!(!s.contains("? B"), "列表行 ? B 形态上移退役（v1.49）: {s}");
        assert!(s.contains("LT -"), "LT -: {s}");
        assert!(!s.contains("--:--"), "未知大小不显示 ETA 表盘: {s}");
        let t = mk_streaming(TaskState::Paused);
        let s = text_of(&stat_row(&t, 0));
        assert!(!s.contains("? B"), "暂停行无伪造尺寸: {s}");
        assert!(s.contains("LT -"), "{s}");
        let t = mk_streaming(TaskState::Failed);
        assert!(!text_of(&stat_failed(&t)).contains("? B"));
        let mut t2 = mk(TaskState::Downloading, false);
        t2.speed = 1_000_000.0;
        let s2 = text_of(&stat_http_rest(&t2));
        assert!(!s2.contains("MB"), "尺寸对已上移退役: {s2}");
        assert!(
            s2.contains(" LT ") && !s2.contains(" LT -"),
            "ETA 正常: {s2}"
        );
    }

    #[test]
    fn title_row_folds_long_name_to_32_display_cols_with_dots() {
        // FR-01-118/D75：行 1 名称预算 = min(动态预算, 32)，尾部 ... 折叠。
        let mut t = mk(TaskState::Downloading, false);
        t.name = "a".repeat(60);
        let s = text_of(&title_row(&t, false, 80));
        let folded = format!("{}...", "a".repeat(29));
        assert!(s.contains(&folded), "33+ 列名称折叠为 29 列+...: {s}");
        assert!(
            !s.contains("a".repeat(33).as_str()),
            "折叠后不再含完整长名: {s}"
        );
        let mut cjk = mk(TaskState::Downloading, false);
        cjk.name = "中".repeat(20);
        let s2 = text_of(&title_row(&cjk, false, 80));
        let cjk_folded = format!("{}...", "中".repeat(14));
        assert!(
            s2.contains(&cjk_folded),
            "宽字符不劈半（14 字 28 列+...）: {s2}"
        );
        let mut short = mk(TaskState::Downloading, false);
        short.name = "short-name.bin".to_string();
        let s3 = text_of(&title_row(&short, false, 80));
        assert!(
            s3.contains("short-name.bin") && !s3.contains("..."),
            "预算内原样: {s3}"
        );
        let mut exact = mk(TaskState::Downloading, false);
        exact.name = "b".repeat(32);
        let s4 = text_of(&title_row(&exact, false, 80));
        assert!(
            s4.contains("b".repeat(32).as_str()),
            "恰 32 列原样不折叠: {s4}"
        );
    }

    #[test]
    fn sp_txt_bracket_form_uses_tracker_values() {
        // FR-02-37 v1.2/D78：x1(x2)/y1(y2)；v1.3/D80③ y1 = 非种子 peers 数由注入层直存，显示直读；tracker 未知省括号段。
        let mut t = mk(TaskState::Downloading, true);
        t.seeders = 12;
        t.peers = 35;
        t.tracker_seeds = Some(45);
        t.tracker_peers = Some(120);
        assert_eq!(sp_txt(&t), "12(45)/35(120)");
        t.tracker_seeds = None;
        t.tracker_peers = None;
        assert_eq!(sp_txt(&t), "12/35", "tracker 未知括号段省略（D78②）");
        t.tracker_seeds = Some(45);
        assert_eq!(sp_txt(&t), "12(45)/35", "单侧未知仅省该侧括号");
    }

    #[test]
    fn bt_and_http_info_line_uses_lt_label() {
        // FR-02-38 v1.21/v1.22/D77：BT 下载臂与 HTTP 行「剩余」→「LT」，两态同改。
        let mut bt = mk(TaskState::Downloading, true);
        bt.speed = 1000.0;
        bt.total = 10_000_000;
        bt.downloaded = 5_000_000;
        let s = text_of(&stat_bt_rest(&bt));
        assert!(
            s.contains(" LT ") && !s.contains("剩余"),
            "BT 下载臂 LT: {s}"
        );
        let http = mk(TaskState::Paused, false);
        let s2 = text_of(&stat_http_rest(&http));
        assert!(
            s2.contains(" LT -") && !s2.contains("剩余"),
            "HTTP 暂停臂 LT -: {s2}"
        );
    }

    #[test]
    fn task_lines_anim_threading() {
        let t = mk_streaming(TaskState::Downloading);
        let l = task_lines(&t, false, 60, 0, 4);
        let joined: String = l[1].spans.iter().map(|x| x.content.as_ref()).collect();
        assert!(joined.contains('█'));
    }

    #[test]
    fn stat_failed_paused_renders_like_plain_paused() {
        let mut suspended = mk(TaskState::Paused, false);
        suspended.retries = 2;
        suspended.error = Some("连接超时".to_string());
        let plain = mk(TaskState::Paused, false);
        assert_eq!(
            text_of(&stat_row(&suspended, 0)),
            text_of(&stat_row(&plain, 0)),
            "失败挂起与普通暂停统计行一致"
        );
        let s = text_of(&stat_row(&suspended, 0));
        assert!(!s.contains("重试"), "不显示重试计数: {s}");
        assert!(!s.contains("不再自动重试"), "不显示挂起话术: {s}");
        assert!(!s.contains("已暂停（失败）"), "不显示细分状态文案: {s}");
    }

    #[test]
    fn stat_failed_countdown_without_size() {
        let mut x = mk(TaskState::Failed, false);
        x.retries = 2;
        x.retry_in = Some(2.4);
        let s = text_of(&stat_failed(&x));
        assert!(s.contains("重试 2/3"), "{s}");
        assert!(s.contains("3s 后重试"));
        assert!(!s.contains("MB"), "尾随尺寸对已上移退役（v1.49）: {s}");
        assert_eq!(s.matches(" · ").count(), 1, "仅重试·倒计时一处间隔: {s}");
        let mut x = mk(TaskState::Failed, false);
        x.retry_in = None;
        assert!(text_of(&stat_failed(&x)).contains("不自动重试"));
        let mut x = mk(TaskState::Failed, false);
        x.fail_kind = Some(FailKind::Fatal);
        assert!(text_of(&stat_failed(&x)).contains("不自动重试"));
    }

    #[test]
    fn stat_queued_slot_and_position() {
        let mut x = mk(TaskState::Queued, false);
        x.has_slot = false;
        let s = text_of(&stat_queued(&x, 2));
        assert!(s.contains("排队第 2 位"), "{s}");
        x.has_slot = true;
        let s = text_of(&stat_queued(&x, 0));
        assert!(s.contains("已获得下载槽位"), "{s}");
        let mut x = mk(TaskState::Queued, false);
        x.total = 0;
        let s = text_of(&stat_queued(&x, 0));
        assert!(
            !s.contains("未知"),
            "尾随尺寸/未知项已上移退役（v1.49）: {s}"
        );
        let x = mk(TaskState::Queued, false);
        let s = text_of(&stat_queued(&x, 0));
        assert!(!s.contains("MB"), "等待行无尺寸: {s}");
    }

    #[test]
    fn stat_completed_verify_outcomes() {
        let mut x = mk(TaskState::Completed, false);
        let s = text_of(&stat_completed(&x));
        assert!(s.contains("无校验"), "{s}");
        x.checksum = Some(Checksum {
            algo: "MD5",
            value: "d41d8cd98f00b204e9800998ecf8427e".to_string(),
        });
        x.verify_ok = Some(false);
        assert!(text_of(&stat_completed(&x)).contains("MD5 校验失败"));
        x.verify_ok = Some(true);
        let s = text_of(&stat_completed(&x));
        assert!(s.contains("MD5 校验成功"));
        assert!(
            !s.contains(" · "),
            "尾随 ` · total` 已上移退役（v1.49）: {s}"
        );
    }

    #[test]
    fn stat_seeding_speeds_peers_health_share() {
        // FR-02-37/38 + v1.50/v1.21：四值括号形态 + SR + 已上传对/剩余做种整项退役。
        let mut x = mk(TaskState::Seeding, true);
        x.upload_speed = 2048.0;
        x.seeders = 3;
        x.peers = 5;
        x.tracker_seeds = Some(14);
        x.tracker_peers = Some(31);
        x.availability = 1.675;
        x.uploaded = 300_000;
        x.downloaded = 3_000_000;
        x.seed_left = 0.0;
        let s = text_of(&stat_seeding(&x));
        assert!(s.contains("↑"), "{s}");
        assert!(s.contains("3(14)/5(31)/1.675"), "做种臂同构四值形态: {s}");
        assert!(
            s.contains(" SR 0.10"),
            "SR 标签（单空格衔接，2 位小数）: {s}"
        );
        assert!(
            !s.contains("已上传") && !s.contains("300 KB"),
            "已上传对退役: {s}"
        );
        assert!(!s.contains("剩余做种"), "剩余做种项整项退役（v1.21）: {s}");
        x.tracker_seeds = None;
        x.tracker_peers = None;
        let s2 = text_of(&stat_seeding(&x));
        assert!(s2.contains("  3/5/1.675"), "tracker 未知省括号段: {s2}");
    }

    #[test]
    fn share_ratio_qbt_real_ratio_rules() {
        // D74⑦：1% 兑底、∞、0.00 三边界。
        let mut t = mk(TaskState::Seeding, true);
        t.total = 0;
        t.downloaded = 0;
        t.uploaded = 0;
        assert_eq!(share_ratio_text(&t), "0.00", "两者均 0 → 0.00");
        // 分母 0（total 未知且无下载）且上传 > 0 → ∞。
        t.uploaded = 4096;
        assert_eq!(share_ratio_text(&t), "∞");
        t.total = 3_000_000;
        t.downloaded = 1_000; // < 1% total_done → 兑底按 total
        t.uploaded = 150_000;
        assert_eq!(share_ratio_text(&t), "0.05", "1% 兑底: 150000/3000000");
        t.downloaded = 1_500_000;
        t.uploaded = 1_125_000;
        assert_eq!(share_ratio_text(&t), "0.75", "正常口径");
        // 下载量小但 total 已知：兜底后分母非 0，不显 ∞（qBt realRatio 同源）。
        t.total = 3_000_000;
        t.downloaded = 0;
        t.uploaded = 4096;
        assert_eq!(
            share_ratio_text(&t),
            "0.00",
            "兑底分母 total ≠ 0 → 数值口径"
        );
    }

    #[test]
    fn share_spans_label_dim_number_magenta() {
        let mut t = mk(TaskState::Seeding, true);
        t.downloaded = 3_000_000;
        t.uploaded = 300_000;
        let sp = share_spans(&t);
        assert_eq!(sp[0].content, " SR", "单空格衔接（D74④/D77①）");
        assert_eq!(sp[0].style.fg, Some(DIM), "SR 标签 DIM");
        assert_eq!(sp[1].content, " 0.10");
        assert_eq!(
            sp[1].style.fg,
            Some(MAGENTA),
            "数字粉红 MAGENTA（操作者钦定）"
        );
    }

    #[test]
    fn lt_dash_when_display_speed_is_zero_both_arms() {
        // FR-02-38 v1.23/D108：下载中且显示速度 "0 B/s" → LT 显 "-"。
        // 速度恰 0 的原 "--:--" 形态退役（剩余 ÷ 速度在速度趋零时发散）。
        let bt = mk(TaskState::Downloading, true);
        let s = text_of(&stat_bt_rest(&bt));
        assert!(s.ends_with(" LT -"), "BT 下载臂零速 dash: {s}");
        assert!(!s.contains("--:--"), "零速不显 ETA 表盘: {s}");
        let http = mk(TaskState::Downloading, false);
        let s2 = text_of(&stat_http_rest(&http));
        assert!(s2.ends_with(" LT -"), "HTTP 下载臂零速 dash: {s2}");
        assert!(!s2.contains("--:--"), "零速不显 ETA 表盘: {s2}");
    }

    #[test]
    fn lt_dash_covers_tiny_speed_rounding_to_zero() {
        // D108 显示层口径：fmt_speed 显示为 "0 B/s" 即 dash 臂（微小速度
        // 取整显示为 0 与速度恰 0 同臂），不按原始 f64 比较。
        let mut bt = mk(TaskState::Downloading, true);
        bt.speed = 0.4;
        let s = text_of(&stat_bt_rest(&bt));
        assert!(s.contains("↓ 0 B/s"), "微小速度显示层 = 0 B/s: {s}");
        assert!(s.ends_with(" LT -"), "显示层 0 B/s 即 dash: {s}");
        bt.speed = 1.0;
        let s2 = text_of(&stat_bt_rest(&bt));
        assert!(
            s2.contains("  LT ") && !s2.ends_with(" LT -"),
            "非零显示速度 LT 时长不变: {s2}"
        );
    }

    #[test]
    fn lt_eta_unchanged_at_normal_speed() {
        // 正常速度 LT 时长不变、dash 臂不粘滞（下载臂速度恢复即回 eta）。
        let mut bt = mk(TaskState::Downloading, true);
        bt.speed = 2_097_152.0;
        let s = text_of(&stat_bt_rest(&bt));
        assert!(
            s.contains("  LT ") && !s.ends_with(" LT -") && !s.contains("--:--"),
            "BT 正常速度 ETA 不变: {s}"
        );
        let mut http = mk(TaskState::Downloading, false);
        http.speed = 1_048_576.0;
        let s2 = text_of(&stat_http_rest(&http));
        assert!(
            s2.contains("  LT ") && !s2.ends_with(" LT -") && !s2.contains("--:--"),
            "HTTP 正常速度 ETA 不变: {s2}"
        );
    }

    #[test]
    fn stat_bt_rest_and_http_rest_dash_forms() {
        let x = mk(TaskState::Paused, true);
        let s = text_of(&stat_bt_rest(&x));
        assert!(s.contains("↓"), "{s}");
        assert!(
            s.contains("-/-/-"),
            "非活跃 BT 逐位 dash 扩位（FR-02-37）: {s}"
        );
        assert!(s.contains("-/-/- SR"), "dash 臂后单空格衔接分享率: {s}");
        assert!(s.contains(" SR 0.00"), "其余两臂分享率照常（D74⑤）: {s}");
        assert!(!s.contains("↓ -↓ -"), "速度占位不双写: {s}");
        assert_eq!(s.matches("↓ ").count(), 1, "单个 ↓ 箭头: {s}");
        assert!(s.contains(" LT -"), "非活跃臂 LT dash: {s}");
        let x = mk(TaskState::Paused, false);
        let s = text_of(&stat_http_rest(&x));
        assert!(s.contains("↓"), "{s}");
        assert!(
            s.contains(" LT ") && !s.contains("剩余"),
            "HTTP 行 LT（v1.22）: {s}"
        );
    }

    #[test]
    fn stat_http_downloading_layout_matches_demo_spacing() {
        let mut t = mk(TaskState::Downloading, false);
        t.speed = 1_048_576.0;
        let s = text_of(&stat_http_rest(&t));
        assert!(s.contains("MiB/s  "), "速度后 2 列分隔（接 LT 项）: {s}");
        assert!(!s.contains("MiB/s1.0"), "速度与后项不粘连: {s}");
        assert!(
            s.contains("↓ 1.0 MiB/s  LT"),
            "尺寸对退役后速度直接接 LT: {s}"
        );
        let mut t = mk_streaming(TaskState::Downloading);
        t.speed = 500.0;
        let s = text_of(&stat_http_rest(&t));
        assert!(
            s.contains("B/s  ") && s.contains("LT -"),
            "未知大小：无 ? B、LT dash: {s}"
        );
    }

    #[test]
    fn stat_bt_downloading_layout_matches_demo_spacing() {
        // FR-02-37/38：下载臂 `↓ <速度> ↑ <上传>  <x1(x2)/y1(y2)>/<健康度> SR <r>  LT <eta>`。
        let mut t = mk(TaskState::Downloading, true);
        t.speed = 2_097_152.0;
        t.upload_speed = 307_200.0;
        t.seeders = 3;
        t.peers = 5;
        t.availability = 1.675;
        t.downloaded = 1_000_000;
        t.uploaded = 70_000;
        let s = text_of(&stat_bt_rest(&t));
        assert!(s.contains("↓ 2.0 MiB/s"), "{s}");
        assert!(s.contains(" ↑ 300 KiB/s"), "{s}");
        assert!(
            s.contains("  3/5/1.675"),
            "tracker 未知省括号段（D78②）: {s}"
        );
        t.tracker_seeds = Some(14);
        t.tracker_peers = Some(31);
        let s = text_of(&stat_bt_rest(&t));
        assert!(s.contains("  3(14)/5(31)/1.675"), "四值括号形态: {s}");
        assert!(s.contains(" SR 0.07"), "分享率（D74 示例字面口径）: {s}");
        assert!(
            !s.contains("1.0/3.0 MB"),
            "明细统计行尺寸对已上移退役（v1.18）: {s}"
        );
        assert!(
            s.contains("  LT ") && !s.contains("剩余"),
            "BT 下载臂 LT: {s}"
        );
        // 健康度跟随所在项原色：下载臂 FG / 做种臂 MAGENTA（D74③）。
        let sp = stat_bt_rest(&t);
        let seg = sp
            .iter()
            .find(|x| x.content.contains("3(14)/5(31)/1.675"))
            .unwrap();
        assert_eq!(seg.style.fg, Some(FG), "下载臂三段 FG");
        t.state = TaskState::Seeding;
        let sp2 = stat_seeding(&t);
        let seg2 = sp2
            .iter()
            .find(|x| x.content.contains("3(14)/5(31)/1.675"))
            .unwrap();
        assert_eq!(seg2.style.fg, Some(MAGENTA), "做种臂三段 MAGENTA");
    }

    #[test]
    fn task_lines_width_floor_is_20() {
        let x = mk(TaskState::Downloading, false);
        let lines = task_lines(&x, false, 1, 0, 0);
        assert_eq!(lines.len(), 4);
    }
}
