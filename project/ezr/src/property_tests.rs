use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crossterm::event::KeyCode;
use proptest::prelude::*;
use ratatui::prelude::Rect;
use reqwest::header::{HeaderMap, HeaderValue, CONTENT_RANGE};

use crate::app::DialogKind;
use crate::bt::bencode::{decode, decode_all, encode, BValue};
use crate::bt::peer_id::session_peer_id;
use crate::bt::pieces::PieceMap;
use crate::bt::tracker::{bin_string, hex_lower, id20};
use crate::engine::{
    cookie_header_value, parse_content_range, parse_retry_after_header, HostsFile,
};
use crate::model::bt::{BtFile, PeerTransport, PeerTransports, TrackerUrl};
use crate::model::checksum::{
    algo_index_exact_or_default, parse_companion_content, CHECKSUM_ALGOS,
};
use crate::model::chunk::fmt_block_size;
use crate::model::config::ProxyChoice;
use crate::model::idgen::alloc_task_id;
use crate::model::namegen::{
    dedupe, derive_name, from_content_disposition, from_url_path, join_path, sanitize_name,
    sidecar_path_of, DOWNLOADING_EXT, SIDECAR_EXT,
};
use crate::model::retry::{backoff_secs, classify_http_status, decide};
use crate::model::slots::{queue_pos, queue_positions};
use crate::model::speed::SmoothedSpeed;
use crate::model::{is_http_url, protocol_of_url, FailKind, Protocol, Task, TaskState};
use crate::multiline::{MultiLineBuf, MULTI_MAX_LINES};
use crate::scrollbar::{Bar, Hit};
use crate::textfield::w;

fn ml_printable_line() -> proptest::strategy::BoxedStrategy<String> {
    proptest::string::string_regex(r"[^\x00-\x1f\x7f\x80-\x9f\u{0300}-\u{036f}\u{200b}-\u{200f}\u{2060}-\u{2064}\u{fe00}-\u{fe0f}\u{feff}]{0,60}")
        .expect("可打印行策略")
        .boxed()
}

fn ml_click_line() -> proptest::strategy::BoxedStrategy<String> {
    proptest::string::string_regex(r"[a-z0-9 \u{ff01}-\u{ff5e}]{0,40}")
        .expect("点击几何行策略（窄字 + 全角宽字，无零宽无控制符）")
        .boxed()
}

#[derive(Debug, Clone, Copy)]
enum MlOp {
    Ins(char),
    Back,
    Del,
    Nl,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
}

fn ml_sanitized(c: char) -> MlOp {
    MlOp::Ins(if c.is_control() { 'x' } else { c })
}

fn ml_op() -> impl Strategy<Value = MlOp> {
    prop_oneof![
        6 => any::<char>().prop_map(ml_sanitized),
        2 => Just(MlOp::Back),
        2 => Just(MlOp::Del),
        2 => Just(MlOp::Nl),
        2 => Just(MlOp::Left),
        2 => Just(MlOp::Right),
        2 => Just(MlOp::Up),
        2 => Just(MlOp::Down),
        1 => Just(MlOp::Home),
        1 => Just(MlOp::End),
    ]
}

fn ml_buf_from(lines: &[String], wrap: bool, text_w: usize) -> MultiLineBuf {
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

fn ml_total_chars(b: &MultiLineBuf) -> usize {
    b.lines.iter().map(|l| l.len_chars()).sum()
}

fn ml_visual_row(b: &MultiLineBuf, wrap: bool, tw: usize) -> usize {
    if wrap {
        b.cursor_visual(tw).0
    } else {
        b.cursor_visual_nowrap().0
    }
}

proptest! {
    #[test]
    fn prop_fmt_block_size_stable(bytes in 0u64..(1u64 << 40)) {
        let s = fmt_block_size(bytes);
        prop_assert!(!s.is_empty());
        let mb = 1024 * 1024;
        let kb = 1024;
        if bytes >= mb && bytes % mb == 0 {
            prop_assert_eq!(s, format!("{} MB", bytes / mb));
        } else if bytes >= kb && bytes % kb == 0 {
            prop_assert_eq!(s, format!("{} KB", bytes / kb));
        } else {
            prop_assert_eq!(s, format!("{bytes} B"));
        }
    }
}

proptest! {}

proptest! {
    #[test]
    fn prop_retry_decide_rules(
        made_progress in prop::bool::ANY,
        retries in 0u32..20,
        max_retries in 1u32..10,
        retry_after in proptest::option::of(0.01f64..1e6),
        auto_retry in prop::bool::ANY,
        kind in prop::sample::select(&[FailKind::Transient, FailKind::Fatal, FailKind::Verify]),
    ) {
        let (new_retries, d) = decide(kind, made_progress, retries, max_retries, retry_after, auto_retry);
        prop_assert_eq!(new_retries, if made_progress { 1 } else { retries + 1 }, "连续性规则");
        if kind == FailKind::Transient {
            prop_assert_eq!(d.at_limit, new_retries >= max_retries, "at_limit ⟺ 达上限");
            if d.auto {
                prop_assert_eq!(
                    d.delay_secs,
                    retry_after.unwrap_or_else(|| backoff_secs(new_retries))
                );
            }
        } else {
            prop_assert!(!d.auto, "Fatal/Verify 不自动重试");
            prop_assert!(!d.at_limit);
        }
    }

    #[test]
    fn prop_backoff_monotone_capped(a in 1u32..40, b in 1u32..40) {
        let (fa, fb) = (backoff_secs(a), backoff_secs(b));
        if a <= b {
            prop_assert!(fa <= fb, "退避随计数非降");
        }
        prop_assert!(fa <= 60.0 && fb <= 60.0, "封顶 60s");
        prop_assert!([8.0, 16.0, 32.0, 60.0].contains(&fa), "取值域固定四档");
    }
}

proptest! {
    #[test]
    fn prop_sanitize_idempotent(s in prop::collection::vec(any::<char>(), 0..40)) {
        let s = s.into_iter().collect::<String>();
        let once = sanitize_name(&s);
        let twice = sanitize_name(&once);
        prop_assert_eq!(twice.clone(), once.clone(), "sanitize 幂等");
        prop_assert!(!once.contains('/') && !once.contains('\\') && !once.contains(':'));
        prop_assert!(!once.contains('\0'));
        prop_assert!(once.chars().all(|c| (c as u32) >= 0x20), "控制字符已替换");
    }

    #[test]
    fn prop_join_path_trailing_slash_idempotent(
        dir in "[a-z]{0,8}",
        slashes in "[/\\\\]{0,4}",
        name in "[a-z0-9]{1,8}",
    ) {
        let with = join_path(&format!("{dir}{slashes}"), &name);
        let without = join_path(dir.trim_end_matches(['/', '\\']), &name);
        prop_assert_eq!(with, without, "尾分隔符不影响拼接");
    }

    #[test]
    fn prop_dedupe_returns_free_name(
        base in "[a-z]{1,6}\\.bin",
        taken_count in 0usize..6,
    ) {
        let mut taken: std::collections::HashSet<String> = std::collections::HashSet::new();
        if taken_count > 0 {
            taken.insert(base.clone());
            for k in 1..taken_count as u32 {
                taken.insert(format!("{base}.{k}"));
            }
        }
        let got = dedupe(&base, |n| taken.contains(n));
        if taken_count == 0 {
            prop_assert_eq!(got.clone(), base, "base 空闲 → 原样返回");
        }
        prop_assert!(!taken.contains(&got), "结果必须未被占用");
    }
}

proptest! {
    #[test]
    fn prop_ema_bounded(samples in prop::collection::vec(0.0f64..1e6, 1..40)) {
        let mut s = SmoothedSpeed::default();
        let max_sample = samples.iter().cloned().fold(0.0f64, f64::max);
        for x in &samples {
            s.push(*x);
            let v = s.value();
            prop_assert!((0.0..=max_sample).contains(&v), "值域 [0, max]（EMA 凸组合）");
        }
        s.zero();
        prop_assert_eq!(s.value(), 0.0);
    }

    #[test]
    fn prop_ema_converges_constant(target in 0.0f64..1e6, steps in 1usize..40) {
        let mut s = SmoothedSpeed::default();
        let mut prev = f64::INFINITY;
        for _ in 0..steps {
            s.push(target);
            let dist = (s.value() - target).abs();
            prop_assert!(dist <= prev, "恒定输入下距离单调不增");
            prev = dist;
        }
    }
}

proptest! {
    #[test]
    fn prop_validate_value_characterization(
        algo_idx in 0usize..7,
        hex_chars in prop::collection::vec(
            prop::sample::select(&['0', '7', 'a', 'f', 'A', 'F', '9', 'c']),
            0..140,
        ),
        pad in prop::bool::ANY,
    ) {
        let (_, need, _) = crate::model::checksum::CHECKSUM_ALGOS[algo_idx];
        let core: String = hex_chars.iter().collect();
        let raw = if pad { format!("  {core}\t") } else { core.clone() };
        let all_hex = core.chars().all(|c| c.is_ascii_hexdigit());
        match crate::model::checksum::validate_value(algo_idx, &raw) {
            Ok(v) => {
                prop_assert!(all_hex && core.chars().count() == need, "Ok 仅当纯 hex 且位数相符");
                prop_assert_eq!(v, core.to_lowercase(), "归一为小写");
            }
            Err(e) => {
                prop_assert!(!(all_hex && hex_chars.len() == need), "纯 hex 且位数相符必 Ok");
                match e {
                    crate::model::checksum::ChecksumError::NotHex => {
                        prop_assert!(!all_hex, "NotHex 仅因含非 hex 字符");
                    }
                    crate::model::checksum::ChecksumError::BadLength { expected, got } => {
                        prop_assert_eq!(expected, need);
                        prop_assert_eq!(got, core.chars().count(), "BadLength 报 trim 后位数");
                        prop_assert!(all_hex, "位数错误前提是字符合法");
                    }
                }
            }
        }
    }

    #[test]
    fn prop_parse_cli_x_round_trip(
        algo_idx in 0usize..7,
        upper in prop::bool::ANY,
        upper_algo in prop::bool::ANY,
    ) {
        let (disp, need, suffix) = crate::model::checksum::CHECKSUM_ALGOS[algo_idx];
        let hex: String = (0..need)
            .map(|i| char::from_digit((i % 16) as u32, 16).unwrap_or('0'))
            .collect();
        let value = if upper { hex.to_uppercase() } else { hex.clone() };
        let algo = if upper_algo { suffix.to_uppercase() } else { suffix.to_string() };
        let arg = format!("{algo}={value}");
        let got = crate::model::checksum::parse_cli_x(&arg);
        prop_assert!(got.is_ok(), "合法参数必解析成功");
        let (idx, val) = got.unwrap();
        prop_assert_eq!(idx, algo_idx, "算法下标往返");
        prop_assert_eq!(val, hex, "校验值归一小写后往返");
        prop_assert!(crate::model::checksum::parse_cli_x(value.as_str()).is_err(), "缺 = 报错");
        prop_assert!(
            crate::model::checksum::parse_cli_x(&format!("crc32={value}")).is_err(),
            "未知算法（{disp} 组之外）报错"
        );
    }

    #[test]
    fn prop_algo_index_by_name_canonical(algo_idx in 0usize..7, upper in prop::bool::ANY) {
        let (disp, _, _) = crate::model::checksum::CHECKSUM_ALGOS[algo_idx];
        let name = if upper { disp.to_uppercase() } else { disp.to_string() };
        prop_assert_eq!(crate::model::checksum::algo_index_by_name(&name), Some(algo_idx));
        prop_assert_eq!(crate::model::checksum::algo_index_by_name("crc32"), None);
        prop_assert_eq!(crate::model::checksum::algo_index_by_name(""), None);
    }
}

proptest! {
#[test]
fn prop_parse_speed_suffix_and_units(
    n in 0u64..1_000_000,
    unit in prop::sample::select(&["", " b", " KiB", " MiB", " GiB"]),
    space in prop::sample::select(&["", " ", "  "]),
) {
    let s = format!("{space}{n}{unit}");
    prop_assert_eq!(
        crate::model::config::parse_speed(&s),
        crate::model::config::parse_speed(&format!("{s}/s")),
        "『/s』后缀不影响解析结果"
    );
    prop_assert_eq!(
        crate::model::config::parse_speed(&format!("{n} KB")),
        0,
        "旧写法 KB 十进制废弃归零（FR-02-28 v1.11）"
    );
    prop_assert_eq!(
        crate::model::config::parse_speed(&format!("{n} MB")),
        0,
        "旧写法 MB 十进制废弃归零"
    );
    prop_assert_eq!(
        crate::model::config::parse_speed(&format!("{n} KiB")),
        n * 1_024,
        "二进制口径 KiB"
    );
    prop_assert_eq!(
        crate::model::config::parse_speed(&format!("{n} MiB")),
        n * 1_048_576,
        "二进制口径 MiB"
    );
    prop_assert_eq!(
        crate::model::config::parse_speed(&format!("{n} GiB")),
        n * 1_073_741_824,
        "二进制口径 GiB"
    );
}

#[test]
fn prop_parse_speed_normalization_and_zero(
    n in 1u64..1_000_000,
    upper in prop::bool::ANY,
    garbage in "[a-hj-z]{1,6}",
) {
    let s = format!("{n} MiB");
    let variant = if upper { s.to_uppercase() } else { s.to_lowercase() };
    prop_assert_eq!(
        crate::model::config::parse_speed(&variant),
        n * 1_048_576,
        "大小写归一（二进制口径）"
    );
    prop_assert_eq!(
        crate::model::config::parse_speed(&format!("{n}kib")),
        n * 1_024,
        "无空格后缀"
    );
    prop_assert_eq!(
        crate::model::config::parse_speed(&format!("{n}kb")),
        0,
        "旧写法 kb 十进制废弃归零（无空格后缀同废弃）"
    );
    prop_assert_eq!(crate::model::config::parse_speed(garbage.as_str()), 0, "非数字归零（不限速）");
    prop_assert!(
        crate::model::config::parse_speed("1 MiB")
            > crate::model::config::parse_speed("1 KiB")
            && crate::model::config::parse_speed("1 KiB") > crate::model::config::parse_speed("1 b"),
        "单位乘数单调 MiB > KiB > b"
    );
}

#[test]
fn prop_config_from_toml_domain_invariants(
    key in prop::sample::select(&["min_split_kib", "download_slots", "http_concurrency", "max_retries"]),
    v in 0u64..(1u64 << 32),
    garbage in prop::bool::ANY,
) {
    use crate::model::config::Config;
    let text = if garbage {
        "not [valid toml ===".to_string()
    } else {
        let table = match key {
            "download_slots" => "common",
            _ => "http",
        };
        format!("[{table}]\n{key} = {v}")
    };
    if garbage {
        let c = Config::from_toml(&text);
        prop_assert_eq!(c, Config::default(), "垃圾 TOML 全默认");
        return Ok(());
    }
    let parsed = Config::try_from_toml(&text);
    match key {
        "min_split_kib" => {
            if v == 0 {
                prop_assert!(parsed.is_err(), "FR-02-35：0 拒绝启动");
            } else {
                let c = parsed.expect("正值合法");
                prop_assert_eq!(c.min_split_kib, v, "正值透传");
            }
        }
        "download_slots" => {
            if v == 0 {
                prop_assert!(parsed.is_err(), "FR-02-35：0 拒绝启动");
            } else {
                let c = parsed.expect("正值合法");
                prop_assert_eq!(c.download_slots, v as usize, "正值透传");
            }
        }
        "max_retries" => {
            if v == 0 {
                prop_assert!(parsed.is_err(), "FR-02-35：0 拒绝启动");
            } else {
                let c = parsed.expect("正值合法");
                prop_assert_eq!(c.max_retries, v as u32, "正值透传");
            }
        }
        _ => {
            if v == 0 || v > 128 {
                prop_assert!(parsed.is_err(), "FR-02-35：越界拒绝启动");
            } else {
                let c = parsed.expect("范围内合法");
                prop_assert_eq!(c.http_concurrency, v as usize, "范围内透传");
            }
        }
    }
}}

fn slot_task(
    id: u32,
    state: crate::model::TaskState,
    has_slot: bool,
    retry_in: Option<f64>,
) -> crate::model::Task {
    let mut t = crate::model::sample_task();
    t.id = id;
    t.state = state;
    t.has_slot = has_slot;
    t.retry_in = retry_in;
    t
}

fn arb_task_states(
    n: usize,
) -> impl proptest::strategy::Strategy<Value = Vec<crate::model::TaskState>> {
    static STATES: &[crate::model::TaskState] = &[
        crate::model::TaskState::Queued,
        crate::model::TaskState::Downloading,
        crate::model::TaskState::Paused,
        crate::model::TaskState::Verifying,
        crate::model::TaskState::Failed,
        crate::model::TaskState::Completed,
    ];
    prop::collection::vec(prop::sample::select(STATES), n)
}

fn slot_task_vec(
    n: usize,
    states: &[crate::model::TaskState],
    flags: &[bool],
    retry_in: &[Option<f64>],
) -> Vec<crate::model::Task> {
    (0..n)
        .map(|i| {
            slot_task(
                u32::try_from(i).unwrap_or(0) + 1,
                states[i],
                flags[i],
                retry_in[i],
            )
        })
        .collect()
}

proptest! {
    #[test]
    fn prop_slots_allocate_idempotent_capped(
        n in 0usize..12,
        max_slots in 0usize..10,
        initial in prop::collection::vec(prop::bool::ANY, 12),
    ) {
        use crate::model::slots;
        use crate::model::TaskState;
        let mut tasks: Vec<_> =
            slot_task_vec(n, &[TaskState::Queued; 12], &initial, &[None; 12]);
        let used_before = slots::used(&tasks);
        let candidates = n - used_before;
        let free_before = max_slots.saturating_sub(used_before);
        let granted = slots::allocate(&mut tasks, max_slots);
        prop_assert_eq!(
            granted.len(),
            free_before.min(candidates),
            "授予数 = min(空闲, 未持槽数)"
        );
        prop_assert!(slots::used(&tasks) <= max_slots.max(used_before), "容量封顶（既有超额不回收）");
        for id in &granted {
            let t = tasks.iter().find(|t| t.id == *id);
            prop_assert!(t.is_some_and(|t| t.state == TaskState::Queued && t.has_slot), "授予者等待中且持槽");
        }
        for w in granted.windows(2) {
            let pa = tasks.iter().position(|t| t.id == w[0]);
            let pb = tasks.iter().position(|t| t.id == w[1]);
            prop_assert!(pa.is_some_and(|a| pb.is_some_and(|b| a < b)), "授予按列表序");
        }
        let second = slots::allocate(&mut tasks, max_slots);
        prop_assert!(second.is_empty(), "二遍 allocate 零授予");
    }

    #[test]
    fn prop_slots_enforce_idempotent_semantics(
        n in 0usize..12,
        states in arb_task_states(12),
        slots0 in prop::collection::vec(prop::bool::ANY, 12),
        retry_in in prop::collection::vec(proptest::option::of(1.0f64..600.0), 12),
    ) {
        use crate::model::slots;
        use crate::model::TaskState;
        let mut tasks: Vec<_> = slot_task_vec(n, &states, &slots0, &retry_in);
        slots::enforce_invariants(&mut tasks);
        let after_once: Vec<bool> = tasks.iter().map(|t| t.has_slot).collect();
        for t in &tasks {
            match t.state {
                TaskState::Downloading | TaskState::Verifying => prop_assert!(t.has_slot, "下载/校验恒持槽"),
                TaskState::Failed => prop_assert_eq!(t.has_slot, t.retry_in.is_some(), "失败=将自动重试"),
                TaskState::Queued => {}
                _ => prop_assert!(!t.has_slot, "其余态恒不持槽"),
            }
        }
        slots::enforce_invariants(&mut tasks);
        let after_twice: Vec<bool> = tasks.iter().map(|t| t.has_slot).collect();
        prop_assert_eq!(after_twice, after_once, "enforce 幂等");
    }
}

proptest! {
    #[test]
    fn prop_fmt_created_shape_monotone(t1 in 0u64..4_102_444_800, t2 in 0u64..4_102_444_800) {
        use crate::model::fmt_created;
        let s = fmt_created(t1);
        prop_assert_eq!(s.len(), 16, "定宽 16 字符");
        let b = s.as_bytes();
        prop_assert_eq!(b[4], b'-');
        prop_assert_eq!(b[7], b'-');
        prop_assert_eq!(b[10], b' ');
        prop_assert_eq!(b[13], b':');
        prop_assert!(b.iter().enumerate().all(|(i, c)| matches!(i, 4 | 7 | 10 | 13) || c.is_ascii_digit()), "其余全数字");
        prop_assert_eq!(fmt_created(t1 - t1 % 60), s.clone(), "秒位截断不影响分钟显示");
        if t1 <= t2 {
            prop_assert!(s <= fmt_created(t2), "字典序随时间单调");
        }
    }
}

proptest! {
    #[test]
    fn prop_consistency_decision_rules(
        etag in "[a-z0-9]{1,6}",
        size in 0u64..(1u64 << 40),
        etag_probe_missing in prop::bool::ANY,
        etag_stored_missing in prop::bool::ANY,
    ) {
        use crate::model::consistency::{check, Consistency, ServerStamp};
        let stored = ServerStamp {
            etag: if etag_stored_missing { None } else { Some(etag.clone()) },
            last_modified: Some("Wed, 01 Jan 2026 00:00:00 GMT".to_string()),
            size: Some(size),
        };
        prop_assert_eq!(check(&stored, &stored), Consistency::Valid, "等同快照可续传");
        prop_assert_eq!(check(&stored, &stored), check(&stored, &stored));
        let probed_size = ServerStamp { size: Some(size.wrapping_add(1)), ..stored.clone() };
        prop_assert_eq!(check(&stored, &probed_size), Consistency::Invalidated);
        let probed_no_etag = ServerStamp { etag: None, ..stored.clone() };
        if stored.etag.is_some() {
            prop_assert_eq!(check(&stored, &probed_no_etag), Consistency::Invalidated, "服务器不再返回 ETag → 失效");
        } else {
            prop_assert_eq!(check(&stored, &probed_no_etag), Consistency::Valid, "stored 未记录 → 宽容");
        }
        let mut incomplete = stored.clone();
        incomplete.size = None;
        prop_assert_eq!(check(&incomplete, &stored), Consistency::MissingStamp);
        if !etag_stored_missing && !etag_probe_missing {
            let probed_diff = ServerStamp { etag: Some(format!("{etag}x")), ..stored.clone() };
            prop_assert_eq!(check(&stored, &probed_diff), Consistency::Invalidated);
        }
    }
}

proptest! {
    #[test]
    fn prop_sidecar_json_round_trip(
        etag in proptest::option::of("[a-z0-9]{1,8}"),
        last_modified in proptest::option::of("[A-Z][a-z]{2}, 01 Jan 2026 00:00:00 GMT"),
        size in 1u64..(1u64 << 40),
        segs in prop::collection::vec((0u64..(1u64 << 20), 1u64..(1u64 << 20), 1u64..(1u64 << 20)), 0..8),
        algo in proptest::option::of(prop::sample::select(&["MD5", "SHA-1", "SHA-256", "Adler-32"])),
        proto in prop::sample::select(&[crate::model::Protocol::Http, crate::model::Protocol::Https]),
    ) {
        use crate::model::sidecar::{Sidecar, SidecarSegment, SidecarTask, SidecarValidators};
        use crate::model::Checksum;
        let expected = algo.map(|a| Checksum { algo: a, value: "0123abcd".to_string() });
        let task = SidecarTask {
            id: 7,
            added_at: 1_770_000_000,
            save_dir: "/dl".to_string(),
            concurrency: 4,
            protocol: proto,
        };
        let segments: Vec<SidecarSegment> = segs
            .iter()
            .scan(0u64, |pos, &(_, c, e)| {
                let start = *pos;
                let cursor = start + (c % e.max(1));
                let end = start + e.max(1);
                *pos = end;
                Some((start, cursor.min(end), end))
            })
            .collect();
        let sc = Sidecar::build(
            SidecarValidators {
                etag,
                etag_host: None,
                last_modified,
                digests: Vec::new(),
                by_digest: false,
            },
            size,
            &segments,
            None,
            expected.as_ref(),
            task,
        );
        prop_assert_eq!(sc.version, crate::model::sidecar::SIDECAR_VERSION, "build 恒当前版本");
        let text = serde_json::to_string(&sc).unwrap();
        prop_assert!(!text.contains("final_url"), "序列化不得含 final_url 键: {text}");
        prop_assert!(!text.contains("scheduler"), "scheduler 字段退役: {text}");
        let loaded: Sidecar = serde_json::from_str(&text).unwrap();
        prop_assert_eq!(&loaded, &sc, "JSON 往返全字段保真");
        prop_assert_eq!(
            loaded.downloaded,
            sc.segments.iter().map(|&(s, c, _)| c - s).sum::<u64>(),
            "downloaded = Σ(cursor-start)"
        );
    }

    #[test]
    fn prop_registry_round_trip_and_projection(
        k in 0usize..6,
        states in arb_task_states(6),
        totals in prop::collection::vec(0u64..(1u64 << 40), 6),
        downloaded_frac in prop::collection::vec(0u64..101, 6),
        retries in prop::collection::vec(0u32..12, 6),
        with_checksum in prop::collection::vec(prop::bool::ANY, 6),
        algo in prop::sample::select(&["MD5", "SHA-256", "Adler-32"]),
    ) {
        use crate::model::registry::Registry;
        use crate::model::sidecar::ChecksumCompat;
        let mut tasks = Vec::new();
        for i in 0..k {
            let mut t = crate::model::sample_task();
            t.id = u32::try_from(i).unwrap_or(0) + 1;
            t.state = states[i];
            t.total = totals[i];
            t.downloaded = totals[i] * downloaded_frac[i] / 100;
            t.retries = retries[i];
            if with_checksum[i] {
                t.checksum = Some(crate::model::Checksum {
                    algo,
                    value: "0123abcd0123abcd".to_string(),
                });
            }
            tasks.push(t);
        }
        let reg = Registry::from_tasks(&tasks);
        for (i, snap) in reg.tasks.iter().enumerate() {
            prop_assert_eq!(snap.id, tasks[i].id, "任务 ID 随快照保留");
        }
        let text = serde_json::to_string(&reg).unwrap();
        let loaded = serde_json::from_str::<Registry>(&text).unwrap();
        prop_assert_eq!(
            serde_json::to_string(&loaded).unwrap(),
            text,
            "注册表 JSON 往返保真"
        );
        for snap in &reg.tasks {
            let back = crate::model::registry::TaskSnapshot::from(&crate::model::Task::from(snap));
            prop_assert_eq!(
                serde_json::to_string(&back).unwrap(),
                serde_json::to_string(snap).unwrap(),
                "快照投影往返保真"
            );
        }
        for (i, snap) in reg.tasks.iter().enumerate() {
            if with_checksum[i] {
                prop_assert!(
                    snap.checksum.as_ref().is_some_and(|c: &ChecksumCompat| c.algo == algo),
                    "校验期望随投影保留"
                );
            }
        }
    }
}

fn text_with_wide() -> impl proptest::strategy::Strategy<Value = String> {
    proptest::collection::vec(
        prop_oneof![
            3 => any::<char>(),
            2 => proptest::char::range('\u{4E00}', '\u{9FA5}'),
            1 => proptest::char::range('\u{3000}', '\u{303F}'),
            1 => proptest::char::range('\u{FF00}', '\u{FF60}'),
        ],
        0..48,
    )
    .prop_map(|chars| chars.into_iter().collect())
    .prop_filter(
        "排除零宽字符（w() 按 0 计，宽度下界不论及）",
        |s: &String| {
            !s.chars().any(|c| {
                let u = c as u32;
                (0xFE00..=0xFE0F).contains(&u)
                    || (0x200B..=0x200F).contains(&u)
                    || u == 0x2060
                    || u == 0xFEFF
            })
        },
    )
}

fn zero_width_text() -> impl proptest::strategy::Strategy<Value = String> {
    proptest::collection::vec(
        prop_oneof![
            proptest::char::range('\u{FE00}', '\u{FE0F}'),
            proptest::char::range('\u{200B}', '\u{200F}'),
            proptest::char::range('\u{2060}', '\u{2060}'),
            proptest::char::range('\u{FEFF}', '\u{FEFF}'),
        ],
        0..48,
    )
    .prop_map(|chars| chars.into_iter().collect())
}

proptest! {

    #[test]
    fn prop_text_width_within_bounds(s in text_with_wide()) {
        let n = s.chars().count();
        let width = crate::ui::w(&s);
        prop_assert!(width >= n, "宽度下界（每字符至少 1 列）");
        prop_assert!(width <= 2 * n, "宽度上界（每字符至多 2 列）");
    }

    #[test]
    fn prop_text_zero_width_is_free(s in zero_width_text()) {
        prop_assert_eq!(crate::ui::w(&s), 0, "纯零宽串显示宽为 0");
    }

    #[test]
    fn prop_truncate_bounded_and_idempotent(
        s in text_with_wide(),
        max in 1usize..=80,
    ) {
        let once = crate::ui::truncate(&s, max);
        prop_assert!(crate::ui::w(&once) <= max, "截断后显示宽度不超预算");
        let twice = crate::ui::truncate(&once, max);
        prop_assert_eq!(&twice, &once, "截断幂等");
    }

    #[test]
    fn prop_pad_right_exact_and_idempotent(
        s in text_with_wide(),
        width in 0usize..=60,
    ) {
        let once = crate::ui::pad_right(&s, width);
        prop_assert_eq!(
            crate::ui::w(&once),
            std::cmp::max(crate::ui::w(&s), width),
            "填充后显示宽度恰为 max(原宽, 目标宽)"
        );
        let twice = crate::ui::pad_right(&once, width);
        prop_assert_eq!(&twice, &once, "填充幂等");
    }

    #[test]
    fn prop_fmt_dur_round_trip(secs in 0u64..1_000_000) {
        fn parse_back(text: &str) -> Option<u64> {
            let parts: Vec<&str> = text.split(':').collect();
            match parts.as_slice() {
                [h, m, sec] => Some(
                    h.parse::<u64>().ok()? * 3600
                        + m.parse::<u64>().ok()? * 60
                        + sec.parse::<u64>().ok()?,
                ),
                [m, sec] => Some(m.parse::<u64>().ok()? * 60 + sec.parse::<u64>().ok()?),
                _ => None,
            }
        }
        let text = crate::ui::fmt_dur(secs);
        prop_assert_eq!(
            parse_back(&text),
            Some(secs),
            "时长格式化往返保真"
        );
        prop_assert_eq!(
            crate::ui::fmt_eta(Some(secs)),
            text,
            "eta(Some) 与 dur 同口径"
        );
        prop_assert_eq!(crate::ui::fmt_eta(None), "--:--", "eta(None) 恒占位符");
    }

    #[test]
    fn prop_fmt_size_suffix_domain(
        bytes in 0u64..u64::MAX,
        x in 0u64..(1u64 << 50),
        y in 0u64..(1u64 << 50),
    ) {
        let unit_of = |total: u64| {
            if total >= 1_000_000_000 { "GB" } else if total >= 1_000_000 { "MB" } else if total >= 1_000 { "KB" } else { "B" }
        };
        let single = crate::ui::fmt_size(bytes);
        let expected = unit_of(bytes);
        prop_assert!(
            single.ends_with(&format!(" {expected}")),
            "fmt_size 后缀封闭域与阈值口径"
        );
        let pair = crate::ui::fmt_size_pair(x, y);
        let expected_pair = unit_of(y);
        prop_assert!(
            pair.ends_with(&format!(" {expected_pair}")),
            "fmt_size_pair 单位绑定总量"
        );
        prop_assert!(pair.contains('/'), "配对格式恒含分隔符");
    }

    #[test]
    fn prop_fmt_speed_suffix_domain(bps in 0.0f64..1e15) {
        prop_assert_eq!(
            crate::ui::fmt_speed(-0.0),
            crate::ui::fmt_speed(0.0),
            "负零归一"
        );
        let text = crate::ui::fmt_speed(bps);
        let expected = if bps >= 1_073_741_824.0 {
            "GiB/s"
        } else if bps >= 1_048_576.0 {
            "MiB/s"
        } else if bps >= 1024.0 {
            "KiB/s"
        } else {
            "B/s"
        };
        prop_assert!(text.ends_with(expected), "速度后缀封闭域与阈值口径");
        let prefix = text.strip_suffix(expected).and_then(|p| p.trim().parse::<f64>().ok());
        prop_assert!(prefix.is_some(), "数值前缀可解析");
    }
}

fn dialog_key_seq() -> impl Strategy<Value = Vec<KeyCode>> {
    let nav_keys = prop::sample::select(vec![
        KeyCode::Up,
        KeyCode::Down,
        KeyCode::Home,
        KeyCode::End,
        KeyCode::Enter,
        KeyCode::Esc,
        KeyCode::Tab,
        KeyCode::BackTab,
        KeyCode::Backspace,
    ])
    .boxed();
    let char_keys = any::<char>().prop_map(KeyCode::Char).boxed();
    prop::collection::vec(
        prop::strategy::Union::new_weighted(vec![(8, nav_keys), (2, char_keys)]),
        0..60,
    )
}

proptest! {
    #[test]
    fn prop_text_char_caps_and_consumption(
        kind in prop::sample::select(vec![DialogKind::Add, DialogKind::Modify]),
        focus in 0usize..8,
        chars in prop::collection::vec(any::<char>(), 0..320),
    ) {
        let mut d = crate::app::testutil::dialog(kind, focus);
        let is_text = matches!(
            (kind, focus),
            (DialogKind::Add, 0)
                | (DialogKind::Add, 1)
                | (DialogKind::Add, 2)
                | (DialogKind::Add, 3)
                | (DialogKind::Modify, 0)
                | (DialogKind::Modify, 1)
        );
        for c in &chars {
            let consumed = crate::app::text_char(kind, &mut d, focus, *c);
            prop_assert_eq!(consumed, is_text, "消费口径与文本字段矩阵一致 (focus={})", focus);
            prop_assert!(d.url.len_chars() <= 300, "URL ≤ 300");
            prop_assert!(d.dir.len_chars() <= 300, "目录 ≤ 300");
            prop_assert!(d.conns.len_chars() <= 2, "并发 ≤ 2 位");
            prop_assert!(d.conns.value.chars().all(|x| x.is_ascii_digit()), "并发仅数字");
            if !d.conns.is_empty() {
                prop_assert!(d.conns_edited, "并发非空时 edited 必已置位");
            }
            prop_assert!(d.down_limit.len_chars() <= 32, "限速 ≤ 32 列");
            prop_assert!(d.up_limit.len_chars() <= 32, "限速 ≤ 32 列");
            let fields = [
                (crate::app::TextField::Url, d.url.len_chars(), d.url.cursor),
                (crate::app::TextField::Dir, d.dir.len_chars(), d.dir.cursor),
                (crate::app::TextField::Conns, d.conns.len_chars(), d.conns.cursor),
                (crate::app::TextField::CkValue, d.ck_value.len_chars(), d.ck_value.cursor),
            ];
            for (f, len, cur) in fields {
                prop_assert!(cur <= len, "{f:?} 光标 ≤ 字段长 (focus={})", focus);
            }
        }
    }

    #[test]
    fn prop_text_backspace_pops_at_most_one(
        kind in prop::sample::select(vec![DialogKind::Add, DialogKind::Modify]),
        focus in 0usize..8,
        seed in prop::collection::vec(any::<char>(), 0..8),
    ) {
        let mut d = crate::app::testutil::dialog(kind, focus);
        let seed_s: String = seed.into_iter().collect();
        d.url.set(seed_s.clone());
        d.dir.set(seed_s.clone());
        d.conns.set("42");
        d.ck_value.set(seed_s.clone());
        d.down_limit.set(seed_s.clone());
        d.up_limit.set(seed_s.clone());
        d.cookies.set_text(&seed_s);
        let is_bs_field = matches!(
            (kind, focus),
            (DialogKind::Add, 0)
                | (DialogKind::Add, 1)
                | (DialogKind::Add, 2)
                | (DialogKind::Add, 3)
                | (DialogKind::Add, 5)
                | (DialogKind::Add, 7)
                | (DialogKind::Modify, 0)
                | (DialogKind::Modify, 1)
                | (DialogKind::Modify, 3)
                | (DialogKind::Modify, 5)
        );
        let (url0, dir0, conns0, ck0) = (
            d.url.value.clone(),
            d.dir.value.clone(),
            d.conns.value.clone(),
            d.ck_value.value.clone(),
        );
        let cursor0 = (
            d.url.cursor,
            d.dir.cursor,
            d.conns.cursor,
            d.ck_value.cursor,
        );
        let consumed = crate::app::text_backspace(kind, &mut d, focus);
        prop_assert_eq!(consumed, is_bs_field, "退格消费口径与字段矩阵一致 (focus={})", focus);
        let expect_pop = |before: &str, after: &str| {
            let mut expect = before.to_string();
            expect.pop();
            assert_eq!(after, expect);
        };
        let follow = |before: usize, len: usize, after: usize| {
            assert_eq!(after, before.saturating_sub(1).min(len), "退格后光标随迁");
        };
        match (kind, focus) {
            (DialogKind::Add, 0) => {
                expect_pop(&url0, &d.url.value);
                follow(cursor0.0, d.url.len_chars(), d.url.cursor);
            }
            (DialogKind::Add, 1) => {
                expect_pop(&dir0, &d.dir.value);
                follow(cursor0.1, d.dir.len_chars(), d.dir.cursor);
            }
            (DialogKind::Add, 5) => {
                expect_pop(&ck0, &d.ck_value.value);
                follow(cursor0.3, d.ck_value.len_chars(), d.ck_value.cursor);
            }
            (DialogKind::Modify, 3) => {
                expect_pop(&ck0, &d.ck_value.value);
                follow(cursor0.3, d.ck_value.len_chars(), d.ck_value.cursor);
            }
            (DialogKind::Add, 7) | (DialogKind::Modify, 5) => {
                assert!(
                    !d.cookies.lines.is_empty(),
                    "Cookies 盒退格后至少保留一行"
                );
                assert!(
                    d.cookies.line().cursor <= d.cookies.line().len_chars(),
                    "Cookies 盒退格后光标不越界（合并/行内弹出语义由 MultiLineBuf 单测覆盖）"
                );
            }
            (DialogKind::Add, 3) | (DialogKind::Modify, 1) => {
                expect_pop(&seed_s, &d.down_limit.value);
            }
            (DialogKind::Add, 2) | (DialogKind::Modify, 0) => {
                expect_pop(&conns0, &d.conns.value);
                prop_assert!(d.conns_edited, "并发退格置 edited");
                follow(cursor0.2, d.conns.len_chars(), d.conns.cursor);
            }
            _ => {
                prop_assert_eq!(&d.url.value, &url0, "非退格字段零变化");
                prop_assert_eq!(&d.dir.value, &dir0, "非退格字段零变化");
                prop_assert_eq!(&d.conns.value, &conns0, "非退格字段零变化");
                prop_assert_eq!(&d.ck_value.value, &ck0, "非退格字段零变化");
                prop_assert_eq!(&d.down_limit.value, &seed_s, "非退格字段零变化");
                prop_assert_eq!(&d.up_limit.value, &seed_s, "非退格字段零变化");
                let _ = &url0;
            }
        }
    }

    #[test]
    fn prop_push_hex_capped_cap_and_charset(
        chars in prop::collection::vec(any::<char>(), 0..200),
    ) {
        let mut d = crate::app::testutil::dialog(DialogKind::Add, 4);
        for c in &chars {
            crate::app::push_hex_capped(&mut d, *c);
            prop_assert!(d.ck_value.len_chars() <= 128, "校验码 ≤ 128");
            prop_assert!(
                d.ck_value.value.chars().all(|x| x.is_ascii_hexdigit()),
                "仅十六进制字符"
            );
        }
    }

    #[test]
    fn prop_dropdown_open_key_sync_and_bounds(
        sel0 in 0usize..=CHECKSUM_ALGOS.len(),
        keys in dialog_key_seq(),
    ) {
        let mut d = crate::app::testutil::dialog(DialogKind::Add, 3);
        d.ck_open = true;
        d.ck_sel = sel0;
        d.ck_type = sel0;
        for k in &keys {
            if !d.ck_open {
                break;
            }
            let was_open = d.ck_open;
            let navigated = matches!(k, KeyCode::Up | KeyCode::Down | KeyCode::Home | KeyCode::End);
            crate::app::dropdown_open_key(&mut d, *k);
            prop_assert!(
                d.ck_sel <= CHECKSUM_ALGOS.len(),
                "ck_sel 恒在下拉 8 项界内（NONE + 7 算法）"
            );
            prop_assert_eq!(d.ck_type, d.ck_sel, "ck_type 与 ck_sel 同步");
            if was_open && navigated {
                prop_assert!(d.ck_open, "选择键保持展开");
            }
            if d.ck_type == crate::model::checksum::CK_NONE {
                prop_assert!(d.ck_value.is_empty(), "选中 NONE 时校验码实时清空");
            }
            if *k == KeyCode::Tab {
                prop_assert_eq!(d.focus, 5, "Tab 关闭并跳焦 5");
            }
            if *k == KeyCode::BackTab {
                prop_assert_eq!(d.focus, 3, "BackTab 关闭并跳焦 3");
            }
        }
    }

    #[test]
    fn prop_proxy_dropdown_open_key_bounds_and_guard(
        n in 0usize..12,
        sel0 in 0usize..12,
        kind in prop::sample::select(vec![DialogKind::Add, DialogKind::Modify]),
        keys in dialog_key_seq(),
    ) {
        let mut d = crate::app::testutil::dialog(kind, 5);
        d.proxy_open = true;
        d.proxy_sel = sel0 % n.max(1);
        for k in &keys {
            if !d.proxy_open {
                break;
            }
            crate::app::proxy_dropdown_open_key(&mut d, n, *k);
            prop_assert!(d.proxy_sel < n.max(1), "proxy_sel 恒在界内（n=0 守卫后 n'=1）");
            let expect_focus = match (kind, k) {
                (DialogKind::Add, KeyCode::Tab) => Some(7),
                (DialogKind::Add, KeyCode::BackTab) => Some(5),
                (DialogKind::Modify, KeyCode::Tab) => Some(5),
                (DialogKind::Modify, KeyCode::BackTab) => Some(3),
                _ => None,
            };
            if let Some(f) = expect_focus {
                prop_assert_eq!(d.focus, f, "关闭并按布局跳焦");
            }
        }
    }
}

proptest! {
    #[test]
    fn prop_save_json_atomic_idempotent(
        value0 in prop::collection::vec(any::<u64>(), 0..20),
        value1 in prop::collection::vec(any::<u64>(), 0..20),
    ) {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-prop-atomic");
        let path = dir.join("snap.json").to_string_lossy().to_string();
        crate::model::save_json_atomic(&value0, &path).unwrap();
        let bytes1 = std::fs::read(&path).unwrap();
        crate::model::save_json_atomic(&value0, &path).unwrap();
        let bytes2 = std::fs::read(&path).unwrap();
        prop_assert_eq!(bytes1, bytes2, "同内容二遍保存字节一致（幂等短路）");
        prop_assert!(
            !dir.join("snap.json.tmp").exists(),
            "幂等跳过不得残留 tmp 文件"
        );
        crate::model::save_json_atomic(&value1, &path).unwrap();
        let parsed: Vec<u64> =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        prop_assert_eq!(parsed, value1, "内容漂移后落盘且可解析还原");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn prop_from_url_path_total_and_shape(
        scheme in "[a-zA-Z]{1,6}",
        host in "[a-z0-9.]{0,12}",
        seg in "[a-zA-Z0-9_%.~-]{0,24}",
    ) {
        let url = format!("{scheme}://{host}/{seg}");
        let _ = from_url_path(&url);
        for (suffix, expect_suffix) in [("%", "%"), ("%2", "%2"), ("%.bin", "%.bin")] {
            let u = format!("http://x/p{suffix}");
            if let Some(name) = from_url_path(&u) {
                prop_assert!(name.ends_with(expect_suffix), "残缺尾 {suffix} 保留原文");
            }
        }
        if let Some(name) = from_url_path("http://x/50%25.bin") {
            prop_assert_eq!(name, "50%.bin");
        }
        let _ = seg;
    }

    #[test]
    fn prop_from_content_disposition_shape(
        disp in "(attachment|inline)?;? ?",
        name in "[a-zA-Z0-9_.\\-]{1,20}",
    ) {
        let cd = format!("{disp}filename={name}");
        match from_content_disposition(&cd) {
            Some(n) => {
                prop_assert!(!n.is_empty());
                prop_assert!(!n.contains('/') && !n.contains('\\') && !n.contains('\0'));
            }
            None => prop_assert!(name.is_empty(), "非空裸 token 应可提取"),
        }
    }

    #[test]
    fn prop_parse_companion_content_stability(
        algo_idx in 0usize..CHECKSUM_ALGOS.len(),
        token in prop::collection::vec("[0-9a-fA-F]", 0..132),
        noise in prop::option::of("[g-zG-Z]{1,4}"),
        tail in prop::option::of("[^\n]{0,20}"),
    ) {
        let (_, need, _) = CHECKSUM_ALGOS[algo_idx];
        let mut tok: String = token.into_iter().collect();
        if let Some(n) = &noise {
            tok = format!("{tok}{n}");
        }
        let content = match &tail {
            Some(t) => format!("{tok} {t}\n"),
            None => format!("{tok}\n"),
        };
        let v = tok.to_lowercase();
        let expect_some = !v.is_empty()
            && v.chars().all(|c| c.is_ascii_hexdigit())
            && v.chars().count() == need
            && noise.is_none();
        match parse_companion_content(algo_idx, &content) {
            Some(sc) => {
                prop_assert!(expect_some, "有效输入才得 Some");
                prop_assert_eq!(sc.algo_idx, algo_idx);
                prop_assert_eq!(sc.value, v);
            }
            None => prop_assert!(!expect_some, "无效输入必须 None"),
        }
    }

    #[test]
    fn prop_parse_retry_after_header(
        secs in prop::option::of(any::<f64>().prop_filter("finite", |v| v.is_finite())),
        junk in "[a-zA-Z]{0,6}",
    ) {
        if let Some(s) = secs {
            let raw = format!("{s}");
            let parsed = parse_retry_after_header(Some(&raw));
            if s >= 0.0 {
                prop_assert_eq!(parsed, Some(s), "非负有限秒数原值返回");
            } else {
                prop_assert_eq!(parsed, None, "负数拒绝");
            }
        }
        prop_assert_eq!(parse_retry_after_header(Some("NaN")), None, "NaN 拒绝");
        if !junk.parse::<f64>().is_ok() {
            prop_assert_eq!(parse_retry_after_header(Some(&junk)), None, "垃圾拒绝");
        }
        prop_assert_eq!(parse_retry_after_header(None), None, "缺头 None");
        prop_assert_eq!(parse_retry_after_header(Some("inf")), Some(f64::INFINITY));
    }

    #[test]
    fn prop_classify_http_status_exhaustive(status in any::<u16>()) {
        let transient =
            status == 408 || status == 429 || (500..=599).contains(&status);
        let kind = classify_http_status(status);
        prop_assert_eq!(matches!(kind, FailKind::Transient), transient);
        if !transient {
            prop_assert!(matches!(kind, FailKind::Fatal));
        }
    }

    #[test]
    fn prop_queue_positions_prefix_count_oracle(
        n in 1usize..14,
        seed in any::<u64>(),
    ) {
        let mut tasks = Vec::new();
        for i in 0..n {
            let mut t = crate::model::sample_task();
            t.id = i as u32 + 1;
            t.state = match (i + seed as usize) % 3 {
                0 => TaskState::Queued,
                1 => TaskState::Paused,
                _ => TaskState::Downloading,
            };
            t.has_slot = (i * 7 + seed as usize).is_multiple_of(2);
            tasks.push(t);
        }
        let mut view: Vec<usize> = (0..n).collect();
        view.sort_by_key(|&i| {
            (i.wrapping_mul(2654435761).wrapping_add(seed as usize)) % 9973
        });
        let positions = queue_positions(&tasks, &view);
        prop_assert_eq!(positions.len(), n);
        for (vi, &ti) in view.iter().enumerate() {
            let waiting = tasks[ti].state == TaskState::Queued && !tasks[ti].has_slot;
            let expect = if waiting {
                view[..=vi]
                    .iter()
                    .filter(|&&pj| {
                        tasks[pj].state == TaskState::Queued && !tasks[pj].has_slot
                    })
                    .count()
            } else {
                0
            };
            prop_assert_eq!(positions[vi], expect, "位次 = 视图前缀等待计数");
        }
        let identity: Vec<usize> = (0..n).collect();
        let positions = queue_positions(&tasks, &identity);
        for (ti, &p) in positions.iter().enumerate() {
            let expect = queue_pos(&tasks, tasks[ti].id).unwrap_or(0);
            prop_assert_eq!(p, expect, "恒等视图下与 queue_pos 数值等价");
        }
    }

    #[test]
    fn prop_algo_index_exact_or_default(variant in "[a-zA-Z0-9_ ]{0,12}") {
        for (i, (disp, _, _)) in CHECKSUM_ALGOS.iter().enumerate() {
            prop_assert_eq!(
                algo_index_exact_or_default(disp),
                i,
                "规范名回查 {}",
                disp
            );
        }
        let expected = CHECKSUM_ALGOS
            .iter()
            .position(|(disp, _, _)| *disp == variant)
            .unwrap_or(3);
        prop_assert_eq!(algo_index_exact_or_default(&variant), expected);
        prop_assert_eq!(algo_index_exact_or_default("sha1"), 3);
    }

    #[test]
    fn prop_url_scheme_helpers(
        scheme in prop::sample::select(vec!["http", "https", "HTTP", "HTTPS", "ftp", "Https", ""]),
        rest in "[^\n]{0,20}",
    ) {
        let url = format!("{scheme}://{rest}");
        let expect_http = url.starts_with("http://") || url.starts_with("https://");
        prop_assert_eq!(is_http_url(&url), expect_http);
        prop_assert_eq!(
            protocol_of_url(&url) == Protocol::Https,
            url.starts_with("https://")
        );
    }

    #[test]
    fn prop_path_suffix_conventions(
        dir in "/[a-z]{0,10}(/)?",
        name in "[a-z0-9]{1,12}",
    ) {
        let t = Task::new_queued(
            1,
            name.clone(),
            Protocol::Http,
            "http://x/f.bin".to_string(),
            dir.clone(),
            4,
            5,
            None,
            ProxyChoice::Direct,
            0,
        );
        prop_assert_eq!(t.sidecar_path(), sidecar_path_of(&dir, &name), "Task 方法 ≡ 散点助手");
        prop_assert_eq!(
            t.sidecar_path(),
            format!("{}{SIDECAR_EXT}", t.target_path()),
            "sidecar ≡ target + .ezr"
        );
        prop_assert_eq!(
            t.downloading_path(),
            format!("{}{DOWNLOADING_EXT}", t.target_path()),
            "downloading ≡ target + .downloading"
        );
    }

    #[test]
    fn prop_task_projection_bounds(
        total in 0u64..(1u64 << 40),
        downloaded in 0u64..(1u64 << 40),
        speed in 0.0f64..1e9,
        state in prop::sample::select(vec![
            TaskState::Queued,
            TaskState::Downloading,
            TaskState::Paused,
            TaskState::Completed,
            TaskState::Failed,
        ]),
    ) {
        let mut t = Task::new_queued(
            1,
            "f.bin".to_string(),
            Protocol::Http,
            "http://x/f.bin".to_string(),
            "/dl".to_string(),
            4,
            5,
            None,
            ProxyChoice::Direct,
            0,
        );
        t.total = total;
        t.downloaded = downloaded;
        t.speed = speed;
        t.state = state;
        let p = t.progress();
        prop_assert!((0.0..=1.0).contains(&p), "progress ∈ [0,1]");
        if total == 0 {
            prop_assert_eq!(p, 0.0, "未知大小 progress = 0");
        }
        if state != TaskState::Downloading || speed <= 0.0 {
            prop_assert!(t.eta_secs().is_none(), "非下载态或零速无 ETA");
        }
        let (x, y, n) = t.chunk_info();
        prop_assert!(u64::from(x) <= y, "已完成段数 ≤ 总段数");
        prop_assert_eq!(n, 0, "HTTP 动态口径无块大小（块语义退役，D99⑤）");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn prop_digest_bytes_output_domain(
        data in prop::collection::vec(any::<u8>(), 0..300),
        algo_idx in 0usize..7,
    ) {
        let digest = crate::model::checksum::digest_bytes(&data, algo_idx);
        let (_, need, _) = CHECKSUM_ALGOS[algo_idx];
        prop_assert_eq!(digest.len(), need, "位数恰为算法表期望值");
        prop_assert!(
            digest.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
            "小写十六进制"
        );
        prop_assert_eq!(
            crate::model::checksum::validate_value(algo_idx, &digest),
            Ok(digest.clone()),
            "计算输出被校验器原样接受"
        );
    }

    #[test]
    fn prop_digest_file_matches_bytes(
        data in prop::collection::vec(any::<u8>(), 0..(1 << 20)),
        algo_idx in 0usize..7,
    ) {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-prop-digest");
        let path = dir.join("payload.bin");
        std::fs::write(&path, &data).unwrap();
        let streamed =
            crate::model::checksum::digest_file(&path.to_string_lossy(), algo_idx).unwrap();
        let inmem = crate::model::checksum::digest_bytes(&data, algo_idx);
        prop_assert_eq!(streamed, inmem, "流式 == 内存 同内容同摘要");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn prop_endpoint_url_bracket_iff_colon(
        ip in "[0-9a-fA-F:]{2,50}",
    ) {
        let cfg = crate::model::config::ProxyConfig {
            name: "p".to_string(),
            kind: crate::model::config::ProxyKind::Http,
            ip: ip.clone(),
            port: 1,
            username: None,
            password: None,
        };
        let url = cfg.endpoint_url();
        if ip.contains(':') {
            prop_assert!(url.contains(&format!("[{ip}]:1")), "含冒号必带方括号: {url}");
        } else {
            prop_assert!(!url.contains('['), "无冒号不加括号: {url}");
        }
    }

    #[test]
    fn prop_endpoint_url_ipv6_parseable(
        segs in prop::collection::vec("[0-9a-fA-F]{1,4}", 8..=8),
        port in 1u16..=65535,
    ) {
        let ip = segs.join(":");
        let cfg = crate::model::config::ProxyConfig {
            name: "p".to_string(),
            kind: crate::model::config::ProxyKind::Http,
            ip: ip.clone(),
            port,
            username: None,
            password: None,
        };
        let url = cfg.endpoint_url();
        prop_assert!(url.contains(&format!("[{ip}]:{port}")), "IPv6 必带方括号: {url}");
        let parsed = url::Url::parse(&url);
        prop_assert!(parsed.is_ok(), "全 8 段方括号形态可被 url 解析: {url}");
        if let Ok(parsed) = parsed {
            prop_assert_eq!(parsed.port_or_known_default(), Some(port), "端口保真");
        }
    }

    #[test]
    fn prop_endpoint_url_plain_ip_parseable(
        ip in "[0-9]{1,3}(\\.[0-9]{1,3}){3}",
        port in 1u16..=65535,
    ) {
        let cfg = crate::model::config::ProxyConfig {
            name: "p".to_string(),
            kind: crate::model::config::ProxyKind::Socks5,
            ip,
            port,
            username: None,
            password: None,
        };
        let url = cfg.endpoint_url();
        prop_assert!(!url.contains('['), "无冒号 ip 不加方括号: {url}");
        prop_assert!(url::Url::parse(&url).is_ok(), "点分形态可解析: {url}");
    }
}

proptest! {
    #[test]
    fn prop_task_progress_bounded(total in 0u64..(1 << 40), downloaded in 0u64..(1 << 40)) {
        let mut t = crate::model::sample_task();
        t.total = total;
        t.downloaded = downloaded;
        let p = t.progress();
        prop_assert!((0.0..=1.0).contains(&p), "progress 越界: {p}");
        if total == 0 {
            prop_assert_eq!(p, 0.0);
        }
    }

    #[test]
    fn prop_task_eta_none_gates(
        state in prop::sample::select(&[
            TaskState::Queued, TaskState::Paused, TaskState::Downloading,
            TaskState::Verifying, TaskState::Completed, TaskState::Failed,
        ]),
        speed in -1.0f64..1e9,
        total in 0u64..(1 << 40),
        downloaded in 0u64..(1 << 40),
    ) {
        let mut t = crate::model::sample_task();
        t.state = state;
        t.speed = speed;
        t.total = total;
        t.downloaded = downloaded.min(total);
        let eta = t.eta_secs();
        if state != TaskState::Downloading || speed <= 0.0 {
            prop_assert_eq!(eta, None, "非下载态/零速恒 None");
        } else {
            prop_assert!(eta.is_some(), "下载中正速必有 ETA");
            if let Some(secs) = eta {
                prop_assert!(secs < u64::MAX, "非饱和有限值");
            }
        }
    }

    #[test]
    fn prop_task_paths_suffix_invariants(
        dir in "[a-zA-Z0-9_./-]{0,40}",
        name in "[a-zA-Z0-9_-]{1,30}",
    ) {
        let mut t = crate::model::sample_task();
        t.save_dir = dir;
        t.name = name.clone();
        let target = t.target_path();
        prop_assert_eq!(t.downloading_path(), format!("{target}{}", crate::model::namegen::DOWNLOADING_EXT));
        prop_assert_eq!(t.sidecar_path(), format!("{target}{}", crate::model::namegen::SIDECAR_EXT));
        prop_assert!(target.ends_with(&name), "目标路径以文件名收尾");
    }
}

proptest! {
    #[test]
    fn prop_speed_window_rate_bounded(
        n in 1usize..40,
        base_ms in 0u64..600_000,
        cums in prop::collection::vec(any::<u64>(), 1..40),
    ) {
        let t0 = std::time::Instant::now();
        let mut w = crate::model::speed::SpeedWindow::new();
        let mut last = None;
        for i in 0..n {
            let at = t0 + std::time::Duration::from_millis(base_ms + i as u64 * 120);
            let c = cums[i % cums.len()];
            w.push(at, c);
            last = Some(at);
        }
        let rate = w.rate();
        prop_assert!(rate >= 0.0, "速率恒非负: {rate}");
        let (cmin, cmax) = cums.iter().fold((u64::MAX, 0u64), |(lo, hi), &c| {
            (lo.min(c), hi.max(c))
        });
        let bound = (cmax.saturating_sub(cmin)) as f64 / 0.05;
        prop_assert!(rate <= bound + 1e-9, "速率超极差上界: rate={rate} bound={bound}");
        prop_assert_eq!(w.last_push(), last, "last_push = 最后推进时刻");
    }
}

proptest! {
    #[test]
    fn prop_throttle_bucket_step_invariants(
        rate in 1.0f64..1e9,
        tokens in 0.0f64..1e9,
        elapsed in 0.0f64..1e4,
        remaining in 0.0f64..1e12,
    ) {
        let cap = rate * crate::engine::BURST_SECS;
        let available = (tokens + elapsed * rate).min(cap);
        let (tokens_after, taken, wait) =
            crate::engine::bucket_step(rate, tokens, elapsed, remaining, crate::engine::BURST_SECS, crate::engine::SLEEP_MS);
        prop_assert_eq!(taken, remaining.min(available), "取走 = min(remaining, 可用)");
        prop_assert!(
            (taken + tokens_after - available).abs() <= available.abs() * 1e-9,
            "预算守恒（相对容差 1e-9，f64 极端量级存在 1-ULP 舍入差）: taken={taken} after={tokens_after} avail={available}"
        );
        prop_assert!(tokens_after >= 0.0 && tokens_after <= cap, "桶余钳制 [0, cap]");
        if remaining <= available {
            prop_assert_eq!(wait, 0, "取足收束");
        } else {
            let deficit_ms = (remaining - available) / rate * 1000.0;
            let proportional = deficit_ms.round();
            let expect = if proportional < 1.0 {
                crate::engine::SLEEP_MS
            } else {
                proportional as u64
            };
            prop_assert_eq!(
                wait,
                expect,
                "FR-05-02：等待按差额比例，仅 <1 ms 落入 SLEEP_MS 防忙轮询"
            );
        }
    }
}

proptest! {
    #[test]
    fn prop_thread_count_data_plane(
        conns in prop::collection::vec(
            (0u64..(1 << 20), 0u64..(1 << 20), 0u64..(1 << 20)),
            0..12,
        ),
        downloading in prop::bool::ANY,
    ) {
        let mut t = crate::model::sample_task();
        t.state = if downloading {
            TaskState::Downloading
        } else {
            TaskState::Paused
        };
        t.connections = conns
            .iter()
            .map(|&(s, len, done)| {
                let end = s.saturating_add(len);
                crate::model::Connection {
                    id: 1,
                    start: s,
                    end,
                    done: done.min(end - s),
                }
            })
            .collect();
        let expected = t
            .connections
            .iter()
            .filter(|c| {
                let cap = c.end.saturating_sub(c.start);
                if downloading {
                    cap > 0 && c.done < cap
                } else {
                    cap > 0
                }
            })
            .count();
        prop_assert_eq!(t.thread_count(), expected, "thread_count 数据面口径");
    }
}

proptest! {
    #[test]
    fn prop_derive_name_fallback_chain(
        cd in prop::option::of(prop::collection::vec(any::<char>(), 0..24)),
        seg_a in "[a-zA-Z0-9._\\-]{0,12}",
        seg_b in "[a-zA-Z0-9._\\-]{0,12}",
        with_final in prop::bool::ANY,
    ) {
        let cd: Option<String> = cd.map(|v| v.into_iter().collect());
        let final_url = with_final.then(|| format!("http://f.io/{seg_a}"));
        let url = format!("http://o.io/{seg_b}");
        let name = derive_name(cd.as_deref(), final_url.as_deref(), &url);

        prop_assert!(!name.is_empty(), "derive_name 恒产出非空名");
        prop_assert_eq!(name.clone(), sanitize_name(&name), "输出不含路径分隔符/控制字符");

        let cd_pick = cd.as_deref().map(str::trim).filter(|s| !s.is_empty());
        if let Some(n) = cd_pick {
            prop_assert_eq!(name, sanitize_name(n), "CD 非空时最高优先");
        } else if let Some(f) = final_url.as_deref().and_then(from_url_path) {
            prop_assert_eq!(name, sanitize_name(&f), "落点路径段次优先");
        } else if let Some(o) = from_url_path(&url) {
            prop_assert_eq!(name, sanitize_name(&o), "原始 URL 路径段再次之");
        } else {
            prop_assert!(name.starts_with("download-"), "全空时时间戳兜底");
        }
    }

    #[test]
    fn prop_alloc_task_id_fresh_nonzero_unique(
        seed in prop::collection::vec(any::<u32>(), 0..4096),
        rounds in 1usize..8,
    ) {
        let mut used: std::collections::HashSet<u32> = seed.into_iter().collect();
        used.insert(0);
        let mut seen = Vec::new();
        for _ in 0..rounds {
            let id = alloc_task_id(|c| used.contains(&c));
            prop_assert_ne!(id, 0, "0 为保留哨兵，不得分配");
            prop_assert!(!used.contains(&id), "分配结果不得与占用集命中");
            prop_assert!(!seen.contains(&id), "同轮连续分配互不相同");
            seen.push(id);
            used.insert(id);
        }
    }
}

fn arb_ipv4() -> impl Strategy<Value = IpAddr> {
    (any::<u8>(), any::<u8>(), any::<u8>(), any::<u8>())
        .prop_map(|(a, b, c, d)| IpAddr::V4(Ipv4Addr::new(a, b, c, d)))
}

fn arb_ipv6_ula() -> impl Strategy<Value = IpAddr> {
    (any::<u16>(), any::<u16>())
        .prop_map(|(a, b)| IpAddr::V6(Ipv6Addr::new(0xfd00, 0, a, 0, 0, 0, 0, b)))
}

proptest! {
    #[test]
    fn prop_hosts_parse_contract(
        lines in prop::collection::vec(
            (
                prop_oneof![arb_ipv4(), arb_ipv6_ula()],
                prop::collection::vec("[a-z][a-z0-9]{0,7}", 0..4),
                prop::collection::vec("[a-z0-9]{1,6}[!?*#%/]{0,2}", 0..3),
                any::<bool>(),
            ),
            0..10,
        ),
    ) {
        let mut text = String::new();
        let mut text_commented = String::new();
        let mut declared: std::collections::BTreeMap<String, Vec<IpAddr>> = Default::default();
        for (ip, aliases, garbage, comment) in &lines {
            let mut toks: Vec<String> = vec![ip.to_string()];
            for a in aliases {
                toks.push(a.clone());
            }
            let line = toks.join(" ");
            text.push_str(&line);
            text_commented.push_str(&line);
            if *comment {
                text_commented.push_str(" # v146 probe");
            }
            text.push('\n');
            text_commented.push('\n');
            for g in garbage {
                let gl = format!("## {g} {g}=");
                text.push_str(&gl);
                text.push('\n');
                text_commented.push_str(&gl);
                text_commented.push('\n');
            }
            for a in aliases {
                let key = a.to_ascii_lowercase();
                let ips = declared.entry(key).or_default();
                if !ips.contains(ip) {
                    ips.push(*ip);
                }
            }
        }

        let hosts = HostsFile::from_lines(&text);
        let hosts_c = HostsFile::from_lines(&text_commented);

        for s in ["-probe9", "-PROBE9"] {
            prop_assert_eq!(hosts.lookup(s), None, "未声明探针应 None");
        }

        for (alias, expected) in &declared {
            let got = hosts.lookup(alias);
            let want = Some(expected.clone());
            prop_assert_eq!(&got, &want, "命中列表 = 首见序去重声明序列");
            prop_assert_eq!(
                hosts.lookup(&alias.to_ascii_uppercase()),
                got.clone(),
                "大写变体等价"
            );
            prop_assert_eq!(hosts_c.lookup(alias), got.clone(), "行尾注释免疫");
        }
    }

}

fn field_text_full() -> impl proptest::strategy::Strategy<Value = String> {
    proptest::collection::vec(
        prop_oneof![
            5 => proptest::char::range('\u{20}', '\u{7E}'),
            2 => proptest::char::range('\u{4E00}', '\u{9FA5}'),
            1 => Just('\u{FE0E}'),
        ],
        1..40,
    )
    .prop_map(|chars| chars.into_iter().collect())
}

fn field_window_of(
    s: &str,
    cursor: usize,
    budget: usize,
    focused: bool,
) -> crate::textfield::FieldDisplay {
    let mut t = crate::textfield::TextInput::with_value(s.to_string());
    t.set_cursor(cursor);
    t.field_window("", budget, focused)
}

proptest! {
    #[test]
    fn prop_field_window_slice_identity(
        s in field_text_full(),
        cursor in 0usize..48,
        budget in 1usize..=30,
        focused in proptest::bool::ANY,
    ) {
        let fd = field_window_of(&s, cursor, budget, focused);
        let pre_core = fd.pre.strip_prefix('…').unwrap_or(&fd.pre);
        let post_core = fd.post.strip_suffix('…').unwrap_or(&fd.post);
        let expect: String = s
            .chars()
            .skip(fd.win.win_lo)
            .take(fd.win.win_hi - fd.win.win_lo)
            .collect();
        prop_assert_eq!(format!("{pre_core}{post_core}"), expect, "窗口内容 = 原值切片");
        let n = s.chars().count();
        prop_assert!(fd.win.win_lo <= fd.win.win_hi, "窗界有序");
        prop_assert!(fd.win.win_hi <= n, "窗尾不越值域");
        if focused {
            let anchor = cursor.min(n);
            prop_assert!(
                fd.win.win_lo <= anchor && anchor <= fd.win.win_hi,
                "聚焦锚（光标）在窗口内"
            );
        }
    }

    #[test]
    fn prop_field_window_budget_conserved(
        s in field_text_full(),
        cursor in 0usize..48,
        budget in 3usize..=30,
        focused in proptest::bool::ANY,
    ) {
        let fd = field_window_of(&s, cursor, budget, focused);
        let shown = crate::textfield::w(&fd.pre) + crate::textfield::w(&fd.post);
        prop_assert!(shown <= budget, "显示宽 ≤ 预算（含指示符）");
        let narrow_only = s.chars().all(|c| (c as u32) < 0x80 || c == '\u{FE0E}');
        if narrow_only && crate::textfield::w(&s) > budget {
            prop_assert_eq!(shown, budget, "窄字符超宽域内容恰满预算（不动点口径）");
        }
    }

    #[test]
    fn prop_field_window_fits_shows_all(
        s in field_text_full(),
        cursor in 0usize..48,
        slack in 0usize..8,
        focused in proptest::bool::ANY,
    ) {
        let budget = crate::textfield::w(&s) + slack;
        let fd = field_window_of(&s, cursor, budget, focused);
        let n = s.chars().count();
        prop_assert_eq!(fd.win.win_lo, 0, "整值可见：窗头 = 0");
        prop_assert_eq!(fd.win.win_hi, n, "整值可见：窗尾 = 字符数");
        prop_assert_eq!(fd.win.cols.len(), n + 1, "cols = 字符数 + 1");
        prop_assert_eq!(format!("{}{}", fd.pre, fd.post), s, "pre+post = 原值");
    }

    #[test]
    fn prop_click_offset_within_window(
        s in field_text_full(),
        cursor in 0usize..48,
        slack in 0usize..8,
        col in 0u16..200u16,
    ) {
        let budget = crate::textfield::w(&s) + slack;
        let mut fd = field_window_of(&s, cursor, budget, true);
        fd.win.value_x = 40;
        let off = crate::textfield::TextInput::click_offset(&fd.win, col);
        prop_assert!(
            fd.win.win_lo <= off && off <= fd.win.win_hi,
            "点击映射封闭在 [win_lo, win_hi]"
        );
    }

    #[test]
    fn prop_marquee_constant_width_and_periodic(width in 1usize..=60, anim in 0u64..600u64) {
        let color = ratatui::style::Color::Green;
        let block = (width / 4).clamp(4, 8);
        let period = (width + block) as u64;
        let total: usize = crate::ui::marquee_bar(width, anim, color)
            .iter()
            .flat_map(|s| s.content.chars())
            .filter(|c| *c == '█' || *c == '░')
            .count();
        prop_assert_eq!(total, width, "总格数恒定 = width");
        let a: String = crate::ui::marquee_bar(width, anim, color)
            .iter()
            .map(|s| s.content.as_ref())
            .collect();
        let b: String = crate::ui::marquee_bar(width, anim + period, color)
            .iter()
            .map(|s| s.content.as_ref())
            .collect();
        prop_assert_eq!(a, b, "帧画面按周期循环");
    }

    #[test]
    fn prop_wrap_text_lossless_and_bounded(s in field_text_full(), width in 1usize..=40usize) {
        let lines = crate::ui::wrap_text(&s, width);
        let joined: String = lines.iter().map(|l| l.as_str()).collect::<Vec<_>>().concat();
        prop_assert_eq!(&joined, &s, "折行零损耗");
        for l in &lines {
            let lw = crate::textfield::w(l);
            prop_assert!(
                lw <= width || l.chars().count() == 1,
                "行宽 ≤ 折行宽（单宽字豁免）: {l:?} w={lw} width={width}"
            );
        }
    }
}

fn arb_bvalue(depth: u32) -> proptest::strategy::BoxedStrategy<BValue> {
    let leaf = prop_oneof![
        any::<i64>().prop_map(BValue::Int),
        prop::collection::vec(any::<u8>(), 0..48).prop_map(BValue::Bytes),
    ];
    if depth == 0 {
        leaf.boxed()
    } else {
        prop_oneof![
            leaf,
            prop::collection::vec(arb_bvalue(depth - 1), 0..6).prop_map(BValue::List),
            prop::collection::btree_map(
                prop::collection::vec(any::<u8>(), 0..24),
                arb_bvalue(depth - 1),
                0..6
            )
            .prop_map(BValue::Dict),
        ]
        .boxed()
    }
}

fn arb_btfile() -> impl Strategy<Value = BtFile> {
    (any::<usize>(), 0u64..1024, any::<bool>())
        .prop_map(|(n, size, selected)| BtFile {
            path: format!("f{n}"),
            size,
            selected,
        })
        .no_shrink()
}

proptest! {
    #[test]
    fn prop_bencode_round_trip(v in arb_bvalue(3)) {
        let bytes = encode(&v);
        let decoded = decode_all(&bytes)
            .unwrap_or_else(|e| panic!("规范编码必须可解析: {e}"));
        prop_assert_eq!(&decoded, &v, "编码→解析恒等");
        let re = encode(&decoded);
        prop_assert_eq!(re, bytes, "编码确定性（同值再编码逐字节同形）");
    }

    #[test]
    fn prop_bencode_decode_contract(v in arb_bvalue(2)) {
        let bytes = encode(&v);
        let (decoded, consumed) =
            decode(&bytes).unwrap_or_else(|e| panic!("规范编码必须可解析: {e}"));
        prop_assert_eq!(consumed, bytes.len(), "decode 恰好消费整段编码");
        prop_assert_eq!(decoded, v);
        let mut tail = bytes.clone();
        tail.push(b'x');
        prop_assert!(decode_all(&tail).is_err(), "尾部多余字节必须拒绝");
    }

    #[test]
    fn prop_piece_map_conservation(
        (files, piece_length) in (prop::collection::vec(arb_btfile(), 0..6), 1u32..4096u32)
    ) {
        let pm = PieceMap::new(&files, piece_length);
        let pl = u64::from(piece_length).max(1);
        let selected_sum: u64 =
            files.iter().filter(|f| f.selected).map(|f| f.size).sum();
        prop_assert_eq!(pm.selected_total(), selected_sum, "选中字节守恒");
        let total_all: u64 = files.iter().map(|f| f.size).sum();
        let covered = pm.covered_pieces();
        for w in covered.windows(2) {
            prop_assert!(w[0] < w[1], "覆盖集升序唯一: {} vs {}", w[0], w[1]);
        }
        let num = pm.num_pieces();
        if total_all == 0 {
            prop_assert!(
                covered.is_empty(),
                "全空映射无覆盖 piece"
            );
        } else {
            prop_assert_eq!(
                u64::from(num),
                total_all.div_ceil(pl),
                "piece 数 = total_all/pl 向上取整"
            );
            for p in 0..num {
                let len = pm.piece_len(p);
                prop_assert!(
                    (1..=pl).contains(&len),
                    "片长在 1..=pl: piece={} len={} pl={}",
                    p,
                    len,
                    pl
                );
            }
            let mut planned: u64 = 0;
            for &p in covered {
                let plan = pm.write_plan(p);
                for w in plan.windows(2) {
                    prop_assert!(w[0].0 < w[1].0, "计划内文件下标严格递增");
                }
                let mut prev_hi: u64 = 0;
                for e in &plan {
                    let f = &files[e.0];
                    prop_assert!(
                        f.selected && f.size > 0,
                        "计划只落选中非空文件: idx={}", e.0
                    );
                    prop_assert!(
                        e.1 + e.3 <= f.size,
                        "文件内偏移+长度不越界: idx={} off={} len={}", e.0, e.1, e.3
                    );
                    prop_assert!(
                        e.2 >= prev_hi,
                        "piece 内计划区间不重叠: off={} prev_hi={}", e.2, prev_hi
                    );
                    prev_hi = e.2 + e.3;
                    prop_assert!(
                        prev_hi <= pl,
                        "piece 内计划不越片界: end={} pl={}", prev_hi, pl
                    );
                }
                planned += plan.iter().map(|e| e.3).sum::<u64>();
            }
            prop_assert_eq!(
                planned,
                pm.selected_total(),
                "全部覆盖 piece 的写盘计划字节守恒选中总量"
            );
        }
        let mut file_off: u64 = 0;
        for (i, f) in files.iter().enumerate() {
            let (first, last) = pm.pieces_of_file(i);
            if f.size == 0 {
                prop_assert_eq!(
                    (first, last),
                    (0, 0),
                    "空文件 piece 区间为零: idx={}",
                    i
                );
            } else {
                prop_assert_eq!(
                    u64::from(first),
                    file_off / pl,
                    "首 piece = 文件偏移/piece_len: idx={}",
                    i
                );
                prop_assert_eq!(
                    u64::from(last),
                    (file_off + f.size - 1) / pl,
                    "末 piece = 文件末字节/piece_len: idx={}",
                    i
                );
                if f.selected {
                    for &p in covered {
                        let in_range = p >= first && p <= last;
                        let has_i = pm.write_plan(p).iter().any(|e| e.0 == i);
                        prop_assert_eq!(
                            in_range,
                            has_i,
                            "pieces_of_file 区间与写盘计划交叉一致: idx={} piece={}",
                            i,
                            p
                        );
                    }
                }
            }
            file_off += f.size;
        }
    }
}

proptest! {
    #[test]
    fn prop_speed_limit_fmt_parse_round_trip(v in 0u64..(1u64 << 53)) {
        let text = crate::app::fmt_speed_limit(v);
        if v == 0 {
            prop_assert_eq!(text.as_str(), "0", "0 = 不限速原样");
        } else {
            let expected_unit = if v % 1_073_741_824 == 0 {
                " GiB/s"
            } else if v % 1_048_576 == 0 {
                " MiB/s"
            } else if v % 1024 == 0 {
                " KiB/s"
            } else {
                " B/s"
            };
            prop_assert!(
                text.ends_with(expected_unit),
                "单位选择按 GiB→MiB→KiB→B 精确整倍数优先: v={} text={}",
                v,
                text
            );
        }
        prop_assert_eq!(
            crate::app::parse_speed_limit(&text),
            Some(v),
            "fmt→parse 恒等（v1.40 预填/回显口径，2^53 内 f64 整数精确带）: v={} text={}",
            v,
            text
        );
    }
}

proptest! {
    #[test]
    fn prop_speed_limit_parse_domain(
        n in 0u64..(1u64 << 40),
        unit in prop::sample::select(&[
            "", "B/s", "b", "bps", "K", "KB", "KiB", "kbps", "m", "MB", "MiB", "g", "GB", "GiB",
        ]),
        spaced in prop::bool::ANY,
        slash in prop::bool::ANY,
    ) {
        let mult: u64 = match unit {
            "" | "B/s" | "b" | "bps" => 1,
            "K" | "KB" | "KiB" | "kbps" => 1024,
            "m" | "MB" | "MiB" => 1_048_576,
            "g" | "GB" | "GiB" => 1_073_741_824,
            _ => unreachable!("select 域内单位"),
        };
        let body = if spaced {
            format!("{n} {unit}")
        } else {
            format!("{n}{unit}")
        };
        let raw = if slash { format!("{body}/s") } else { body };
        prop_assert_eq!(
            crate::app::parse_speed_limit(&raw),
            Some(n.saturating_mul(mult)),
            "对话框侧限速解析全别名二进制乘表（bug21 口径，KB/MB/GB 同 MiB 二进制）: raw={}",
            raw
        );
        prop_assert_eq!(
            crate::app::parse_speed_limit(&format!("{n} x")),
            None,
            "未收单位拒绝: n={}",
            n
        );
    }
}

proptest! {
    #[test]
    fn prop_tracker_url_scheme_classification(
        scheme in prop::sample::select(&["http", "https", "ws", "wss", "udp"]),
        host in "[a-z0-9]{1,12}(\\.[a-z]{2,4}){1,2}",
        port in 1u16..=65535u16,
        with_port in prop::bool::ANY,
        tail in prop::bool::ANY,
    ) {
        let authority = if with_port { format!("{host}:{port}") } else { host.clone() };
        let suffix = if tail { "/announce" } else { "" };
        let url = format!("{scheme}://{authority}{suffix}");
        let parsed = TrackerUrl::parse(&url);
        if scheme == "udp" && !with_port {
            prop_assert!(parsed.is_none(), "udp 无端口必须拒绝: url={}", url);
        } else {
            let p = parsed.unwrap_or_else(|| panic!("规范 scheme 必须可解析: url={url}"));
            let family = matches!(
                (&p, scheme),
                (TrackerUrl::Http(_), "http" | "https")
                    | (TrackerUrl::Ws(_), "ws" | "wss")
                    | (TrackerUrl::Udp(_), "udp")
            );
            prop_assert!(family, "scheme 族分类一致: url={}", url);
            match &p {
                TrackerUrl::Http(s) | TrackerUrl::Ws(s) | TrackerUrl::Udp(s) => {
                    prop_assert_eq!(s, &url, "原样保存不重写");
                }
            }
        }
        if scheme == "udp" && with_port {
            prop_assert_eq!(
                crate::model::bt::udp_host_port(&url),
                Some((host.clone(), port)),
                "udp 主机端口对齐: url={}",
                url
            );
        }
        prop_assert!(
            TrackerUrl::parse(&format!("ftp://{host}")).is_none(),
            "未收 scheme 拒绝"
        );
        prop_assert!(
            TrackerUrl::parse(&format!("{scheme}://")).is_none(),
            "空 authority 拒绝"
        );
    }

    #[test]
    fn prop_peer_transport_case_fold_stability_and_round_trip(
        s in ".*",
        variant in prop::sample::select(&[PeerTransport::Tcp, PeerTransport::WebRtc]),
        pad_left in prop::bool::ANY,
        pad_right in prop::bool::ANY,
    ) {
        let folded = PeerTransport::parse(&s);
        let upper = PeerTransport::parse(&s.to_uppercase());
        let lower = PeerTransport::parse(&s.to_lowercase());
        prop_assert_eq!(
            (folded, upper, lower),
            (folded, folded, folded),
            "parse 仅依赖 casefold+trim：大小写变换不影响判定: s={}",
            &s
        );
        prop_assert_eq!(
            PeerTransport::parse(variant.label()),
            Some(variant),
            "label 是 parse 的右逆: label={}",
            variant.label()
        );
        prop_assert_eq!(
            folded.is_some(),
            matches!(s.trim().to_lowercase().as_str(), "tcp" | "webrtc"),
            "接受域精确：当且仅当 casefold+trim 后为 tcp/webrtc: s={}",
            &s
        );
        let padded = format!(
            "{}{}{}",
            if pad_left { "  \t" } else { "" },
            s,
            if pad_right { " \t " } else { "" }
        );
        prop_assert_eq!(
            PeerTransport::parse(&padded),
            folded,
            "首尾空白不改变判定: padded={}",
            &padded
        );
    }

    #[test]
    fn prop_peer_transports_allows_is_field_projection(
        tcp in prop::bool::ANY,
        utp in prop::bool::ANY,
        webrtc in prop::bool::ANY,
    ) {
        let pt = PeerTransports { tcp, utp, webrtc };
        prop_assert_eq!(
            (
                pt.allows(PeerTransport::Tcp),
                pt.allows(PeerTransport::Utp),
                pt.allows(PeerTransport::WebRtc)
            ),
            (tcp, utp, webrtc),
            "allows 是字段投影"
        );
    }

    #[test]
    fn prop_hex_lower_round_trip_charset(bytes in prop::collection::vec(any::<u8>(), 0..64)) {
        let hexed = hex_lower(&bytes);
        prop_assert_eq!(hexed.len(), bytes.len() * 2, "输出长度 = 2×输入");
        prop_assert!(
            hexed
                .chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
            "字符集小写十六进制: {}",
            hexed
        );
        let back: Vec<u8> = hexed
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| {
                let hi = (pair[0] as char).to_digit(16).expect("已验字符集");
                let lo = (pair[1] as char).to_digit(16).expect("已验字符集");
                ((hi << 4) | lo) as u8
            })
            .collect();
        prop_assert_eq!(back, bytes, "hex_lower 可无损还原");
    }

    #[test]
    fn prop_bin_string_latin1_round_trip(bytes in prop::collection::vec(any::<u8>(), 0..64)) {
        let s = bin_string(&bytes);
        let back: Vec<u8> = s.chars().map(|c| u32::from(c) as u8).collect();
        prop_assert_eq!(back, bytes, "latin-1 字节↔char 双射往返");
    }

    #[test]
    fn prop_id20_both_line_forms(bytes in prop::collection::vec(any::<u8>(), 20..=20)) {
        let pid: [u8; 20] = bytes.try_into().unwrap_or([0u8; 20]);
        let as_bin = bin_string(&pid);
        prop_assert_eq!(id20(&as_bin), Some(pid), "20 字符 latin-1 二进制串形态");
        let as_hex = hex_lower(&pid);
        prop_assert_eq!(id20(&as_hex), Some(pid), "40 字符小写 hex 形态");
        prop_assert_eq!(id20(&as_hex[..38]), None, "38 字符拒绝");
        let mut bad = as_hex.clone();
        bad.replace_range(0..1, "g");
        prop_assert_eq!(id20(&bad), None, "非 hex 40 字符拒绝");
    }

    #[test]
    fn prop_peer_id_shape_and_session_stability(_unit in Just(())) {
        let a = session_peer_id();
        let b = session_peer_id();
        prop_assert_eq!(a, b, "会话 peer_id 进程内恒定（OnceLock 单例）");
        prop_assert!(a[..8] == *b"-EZ2000-", "前缀口径");
        for c in &a[8..] {
            prop_assert!(c.is_ascii_alphanumeric(), "随机段字符集字母数字: {}", c);
        }
        prop_assert_eq!(
            id20(&bin_string(&a)),
            Some(a),
            "会话 id 可经 latin-1 形态解析还原"
        );
    }

    #[test]
    fn prop_scrollbar_bar_geometry_monotone(
        panel in prop::collection::vec(any::<u16>(), 4),
        vertical in prop::bool::ANY,
        total in 0usize..5000usize,
        page in 0usize..5000usize,
        pos in 0usize..5000usize,
    ) {
        let rect = Rect {
            x: panel[0].min(200),
            y: panel[1].min(200),
            width: panel[2].min(80),
            height: panel[3].min(80),
        };
        let bar = if vertical {
            Bar::vertical(rect, total, page, pos)
        } else {
            Bar::horizontal(rect, total, page, pos)
        };
        prop_assert_eq!(
            bar.max_pos(),
            total.saturating_sub(page),
            "max_pos = total−page 饱和"
        );
        let tl = bar.track_len();
        let th = bar.thumb_len();
        prop_assert!(th <= tl, "thumb 不越轨道: th={} track={}", th, tl);
        prop_assert_eq!(bar.travel(), tl.saturating_sub(th), "travel = track−thumb");
        let tp = bar.thumb_pos();
        prop_assert!(tp <= bar.travel(), "thumb_pos 不越 travel: tp={}", tp);
        if total <= page {
            prop_assert_eq!(tp, 0, "无滚动空间 thumb 归零");
            prop_assert!(bar.hit(0, 0).is_none(), "无滚动空间无命中");
        } else if page == 0 {
            prop_assert!(
                bar.hit(0, 0).is_none(),
                "page=0 不渲染即无命中（TD-20 显示条件守卫）"
            );
        }
        let half = if vertical {
            Bar::vertical(rect, total, page, pos / 2)
        } else {
            Bar::horizontal(rect, total, page, pos / 2)
        };
        prop_assert!(
            half.thumb_pos() <= tp,
            "thumb_pos 对 pos 单调: half={} full={}",
            half.thumb_pos(),
            tp
        );
        let max = bar.max_pos();
        let travel = bar.travel();
        if max > 0 && travel > 0 {
            prop_assert_eq!(bar.pos_from_thumb(0), 0, "thumb 起点 = pos 0");
            prop_assert_eq!(bar.pos_from_thumb(travel), max, "thumb 终点 = max_pos");
            let back = bar.pos_from_thumb(tp);
            let target = pos.min(max);
            let slack = max / travel + 1;
            prop_assert!(
                back <= target.saturating_add(slack) && back + slack >= target,
                "缩放往返在舍入误差带内: back={} target={} slack={}"
                ,
                back,
                target,
                slack
            );
        }
    }
}

fn link_text() -> impl proptest::strategy::Strategy<Value = String> {
    proptest::collection::vec(
        prop_oneof![
            3 => Just("http://".to_string()),
            3 => Just("https://".to_string()),
            2 => Just("www.".to_string()),
            1 => Just("\u{FE0E}".to_string()),
            6 => "[a-zA-Z0-9.:/_-]{1,5}",
        ],
        0..24,
    )
    .prop_map(|pieces| pieces.concat())
}

proptest! {
    #[test]
    fn prop_break_links_strip_vs15_identity(
        s in "[a-zA-Z0-9.:/_-]{0,40}(https://[a-z]{0,8})?(http://[a-z]{0,8})?(www\\.[a-z]{0,8})?[a-zA-Z0-9.:/_-]{0,40}",
    ) {
        let out = crate::ui::break_links(&s);
        let stripped: String = out.chars().filter(|&c| c != '\u{FE0E}').collect();
        prop_assert_eq!(stripped, s, "strip VS15 还原输入：变换只插入 VS15 不改其他字符");
        prop_assert!(
            !out.contains("http://") && !out.contains("https://") && !out.contains("www."),
            "变换后链接前缀均被 VS15 隔断，不再含裸前缀"
        );
    }

    #[test]
    fn prop_break_links_idempotent(s in link_text()) {
        let once = crate::ui::break_links(&s);
        let twice = crate::ui::break_links(&once);
        prop_assert_eq!(twice, once, "二次应用零增量（VS15 隔断所有插入位）");
    }

    #[test]
    fn prop_link_break_spans_lossless_and_alternation(s in link_text()) {
        use ratatui::style::{Color, Style};
        let base_fg = Color::Rgb(198, 208, 212);
        let shadow_fg = Color::Rgb(198, 208, 211);
        let base = Style::default().fg(base_fg);
        let input = crate::ui::break_links(&s);
        let spans = crate::ui::link_break_spans(&input, base);
        let joined: String = spans.iter().map(|sp| sp.content.to_string()).collect();
        prop_assert!(joined == input, "span 拼接还原输入失败: joined_len={} input_len={}", joined.len(), input.len());
        prop_assert!(!spans.is_empty(), "空输入回退单空 span，永不产出空 vec");
        let k = input.chars().filter(|&c| c == '\u{FE0E}').count();
        prop_assert!(
            spans.len() == k || spans.len() == k + 1,
            "span 数 ∈ {{k, k+1}}（k=VS15 数，尾段空则少一）: len={} k={}",
            spans.len(),
            k
        );
        for (i, sp) in spans.iter().enumerate() {
            let want = if i % 2 == 1 { shadow_fg } else { base_fg };
            prop_assert_eq!(sp.style.fg, Some(want), "shadow 交替：偶位原色奇位影色，臂位={}", i);
        }
    }

    #[test]
    fn prop_conn_flags_domain_invariants(
        conn_id in 0usize..8usize,
        covered in proptest::collection::vec(0u32..8u32, 0..6),
        done_v in proptest::collection::vec(0u32..8u32, 0..6),
        peer_choking in proptest::bool::ANY,
        am_choking in proptest::bool::ANY,
        peer_interested in proptest::bool::ANY,
        has_v in proptest::collection::vec(0u32..8u32, 0..6),
        inbound in proptest::bool::ANY,
        optimistic in proptest::option::of(0usize..8usize),
    ) {
        use std::collections::HashSet;
        const ORDER: [char; 8] = ['D', 'd', 'U', 'u', 'O', 'I', 'K', '?'];
        let done: HashSet<u32> = done_v.iter().copied().collect();
        let out = crate::bt::engine::flags_case(
            conn_id, &covered, &done, peer_choking, am_choking, peer_interested, &has_v,
            inbound, optimistic,
        );
        let chars: Vec<char> = out.chars().collect();
        prop_assert!(chars.iter().all(|c| ORDER.contains(c)) || out == "-",
            "字符域 ⊆ 判定表字符集或空回退: out={}", out);
        if out == "-" {
            prop_assert_eq!(chars.len(), 1, "空回退恰为单字符 -");
        } else {
            let mut seen = Vec::new();
            for c in &chars {
                prop_assert!(!seen.contains(c), "旗标不重复: out={}", out);
                seen.push(*c);
            }
            let idxs: Vec<usize> = chars.iter().map(|c| ORDER.iter().position(|o| o == c).unwrap()).collect();
            prop_assert!(
                idxs.windows(2).all(|w| w[0] < w[1]),
                "旗标按 D/d,U/u,O,I,K,? 规范序严格递增（互斥臂唯一）: out={}",
                out
            );
        }
        let we_want = covered.iter().any(|&p| !done.contains(&p) && has_v.contains(&p));
        prop_assert_eq!(chars.contains(&'D'), we_want && !peer_choking, "D 臂语义: out={}", out);
        prop_assert_eq!(chars.contains(&'d'), we_want && peer_choking, "d 臂语义: out={}", out);
        prop_assert_eq!(chars.contains(&'U'), peer_interested && !am_choking, "U 臂语义: out={}", out);
        prop_assert_eq!(chars.contains(&'u'), peer_interested && am_choking, "u 臂语义: out={}", out);
        prop_assert_eq!(chars.contains(&'K'), !we_want && !peer_choking, "K 臂语义: out={}", out);
        prop_assert_eq!(chars.contains(&'?'), !am_choking && !peer_interested, "? 臂语义: out={}", out);
        prop_assert_eq!(chars.contains(&'O'), optimistic == Some(conn_id), "O 臂语义: out={}", out);
        prop_assert_eq!(chars.contains(&'I'), inbound, "I 臂语义: out={}", out);
    }
}

proptest! {
    #[test]
    fn prop_wrap_segments_partition_and_bounds(
        s in field_text_full(),
        width in 1usize..40usize,
    ) {
        let chars: Vec<char> = s.chars().collect();
        let segs = crate::textfield::wrap_segments(&s, width);
        if chars.is_empty() {
            prop_assert_eq!(segs, vec![(0usize, 0usize)], "空输入退化为单 (0,0) 段");
        } else {
            let mut cursor = 0usize;
            for (start, len) in &segs {
                prop_assert!(
                    *start >= cursor,
                    "段有序不重叠: start={} cursor={}",
                    start,
                    cursor
                );
                for (idx, c) in chars.iter().enumerate().take(*start).skip(cursor) {
                    prop_assert_eq!(*c, ' ', "跳过字符必为断点空格: idx={}", idx);
                }
                prop_assert!(*len >= 1, "非空输入段长 ≥ 1（零长段不存在）");
                prop_assert!(*start + *len <= chars.len(), "段界不越字符域");
                cursor = *start + *len;
            }
            for (idx, c) in chars.iter().enumerate().skip(cursor) {
                prop_assert_eq!(*c, ' ', "未覆盖尾域必为空格: idx={}", idx);
            }
            for (start, len) in &segs {
                let seg: String = chars[*start..*start + *len].iter().collect();
                let segw = crate::textfield::w(&seg);
                prop_assert!(
                    segw <= width || *len == 1,
                    "段宽 ≤ width（单字超宽豁免）: segw={} len={} width={}",
                    segw,
                    len,
                    width
                );
            }
        }
    }

    #[test]
    fn prop_scrollbar_hit_domain_classification(
        px in 0u16..60u16,
        py in 0u16..60u16,
        width in 10u16..100u16,
        height in 6u16..100u16,
        vertical in prop::bool::ANY,
        total in 2usize..2000usize,
        page in 1usize..1999usize,
        pos in 0usize..3000usize,
    ) {
        prop_assume!(page < total);
        let rect = Rect {
            x: px,
            y: py,
            width,
            height,
        };
        let bar = if vertical {
            Bar::vertical(rect, total, page, pos)
        } else {
            Bar::horizontal(rect, total, page, pos)
        };
        let tl = bar.track_len();
        prop_assert!(tl >= 2, "面板下限保证轨道 ≥ 2: tl={}", tl);
        let th = bar.thumb_len();
        prop_assert!(th >= 1, "可滚动时 thumb ≥ 1");
        prop_assert!(th < tl, "可滚动且轨道 ≥ 2 时 thumb < 轨道: th={} tl={}", th, tl);
        let (a, b) = if vertical {
            (py + 1, py + height - 2)
        } else {
            (px + 2, px + width - 3)
        };
        let bar_col = px + width - 1;
        let bar_row = py + height - 1;
        let mut seen_track = 0usize;
        let mut seen_thumb = 0usize;
        let mut line = a;
        while line <= b {
            let h = if vertical {
                bar.hit(bar_col, line)
            } else {
                bar.hit(line, bar_row)
            };
            match h {
                Some(Hit::Head) => prop_assert_eq!(line, a, "Head 仅在箭头起点: line={}", line),
                Some(Hit::Tail) => prop_assert_eq!(line, b, "Tail 仅在箭头终点: line={}", line),
                Some(Hit::Track(i)) => {
                    prop_assert!(i < tl, "Track 下标不越轨道: i={} tl={}", i, tl);
                    seen_track += 1;
                }
                Some(Hit::Thumb(i)) => {
                    prop_assert!(i < th, "Thumb 下标不越 thumb: i={} th={}", i, th);
                    seen_thumb += 1;
                }
                None => {}
            }
            line += 1;
        }
        prop_assert_eq!(seen_thumb, th, "轨道上 Thumb 格数 = thumb_len: seen={} th={}", seen_thumb, th);
        prop_assert_eq!(
            seen_track,
            tl - th,
            "轨道上 Track 格数 = track_len − thumb_len: seen={} tl={} th={}",
            seen_track,
            tl,
            th
        );
        let off_line = if vertical {
            bar.hit(bar_col + 1, a)
        } else {
            bar.hit(a - 1, bar_row)
        };
        prop_assert!(off_line.is_none(), "偏离轴线即无命中");
        let before = if vertical {
            bar.hit(bar_col, a - 1)
        } else {
            bar.hit(a - 1, bar_row - 1)
        };
        prop_assert!(before.is_none(), "箭头起点外侧无命中");
        let after = if vertical {
            bar.hit(bar_col, b + 1)
        } else {
            bar.hit(b + 1, bar_row)
        };
        prop_assert!(after.is_none(), "箭头终点外侧无命中");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn prop_bt_partial_block_round_trip(
        begin in 0u32..(1u32 << 30),
        data in prop::collection::vec(any::<u8>(), 0..128),
    ) {
        use crate::model::bt::BtPartialBlock;
        let blk = BtPartialBlock::encode_block(begin, &data);
        prop_assert_eq!(blk.begin, begin, "begin 字段保真");
        let dec = blk.decode_data();
        prop_assert_eq!(dec.as_deref(), Some(data.as_slice()), "编码→解码往返保真");
        let text = serde_json::to_string(&blk).unwrap();
        let loaded: BtPartialBlock = serde_json::from_str(&text).unwrap();
        prop_assert_eq!(loaded.begin, begin, "JSON 往返 begin 保真");
        let dec = loaded.decode_data();
        prop_assert_eq!(dec.as_deref(), Some(data.as_slice()), "JSON 往返数据保真");
    }

    #[test]
    fn prop_bt_selected_bytes_invariants(
        files in prop::collection::vec(arb_btfile(), 0..6),
        pl in 1u32..=4096u32,
        pieces in prop::collection::vec(0u32..8192u32, 0..40),
    ) {
        use crate::model::bt::BtTaskData;
        let data = BtTaskData {
            piece_length: pl,
            files: files.clone(),
            ..Default::default()
        };
        let f = |ps: &[u32]| data.selected_bytes_of_pieces(ps);
        let selected_total = files.iter().filter(|x| x.selected).map(|x| x.size).sum::<u64>();

        let v = f(&pieces);
        prop_assert!(v <= selected_total, "和不得超过已勾选文件总字节: v={} total={}", v, selected_total);
        let reversed: Vec<u32> = pieces.iter().rev().copied().collect();
        prop_assert_eq!(f(&reversed), v, "逐片累加与次序无关");

        let total: u64 = files.iter().map(|x| x.size).sum();
        let npieces = usize::try_from(total.div_ceil(u64::from(pl))).unwrap_or(usize::MAX);
        let all: Vec<u32> = (0u32..).take(npieces).collect();
        prop_assert_eq!(f(&all), selected_total, "全片覆盖时恰为已勾选文件总字节");

        let beyond: Vec<u32> = all.iter().copied().chain(std::iter::once(u32::MAX)).collect();
        prop_assert_eq!(f(&beyond), f(&all), "越界片号贡献为零");
    }
}

mod planner_props {
    use std::collections::HashSet;

    use super::*;
    use crate::engine::{initial_connections, Claim, Planner, WorkerId};

    fn check_partition(p: &Planner, size: u64) -> Result<(), proptest::test_runner::TestCaseError> {
        let segs = p.segments();
        if size == 0 {
            prop_assert!(segs.is_empty(), "零尺寸应无分段");
            return Ok(());
        }
        let mut expect = 0u64;
        let mut seen: HashSet<WorkerId> = HashSet::new();
        for s in segs {
            prop_assert_eq!(s.start, expect, "分段必须首尾相接");
            prop_assert!(s.start <= s.cursor, "cursor 不得小于 start");
            prop_assert!(s.cursor <= s.reserved, "reserved 不得小于 cursor");
            prop_assert!(s.reserved <= s.end, "reserved 不得越过 end");
            prop_assert!(s.end <= size, "分段不得越过文件末尾");
            if let Some(w) = s.worker {
                prop_assert!(seen.insert(w), "同一 worker 重复持有分段");
            }
            expect = s.end;
        }
        prop_assert_eq!(expect, size, "分段必须恰好覆盖 [0, size)");
        prop_assert_eq!(
            p.downloaded(),
            segs.iter().map(|s| s.cursor - s.start).sum::<u64>(),
            "downloaded 与分段和一致"
        );
        Ok(())
    }

    #[derive(Debug, Clone)]
    enum Op {
        Assign(u32),
        Claim(u32, u64),
        Commit(u32, u64),
        Release(u32),
        Absorb(u32),
    }

    fn arb_ops() -> impl proptest::strategy::Strategy<Value = Vec<Op>> {
        (
            1usize..40,
            prop::collection::vec(
                prop_oneof![
                    (0u32..4).prop_map(Op::Assign),
                    (0u32..4, 1u64..8192).prop_map(|(w, n)| Op::Claim(w, n)),
                    (0u32..4, 1u64..65536).prop_map(|(w, d)| Op::Commit(w, d)),
                    (0u32..4).prop_map(Op::Release),
                    (0u32..4).prop_map(Op::Absorb),
                ],
                0..40,
            ),
        )
            .prop_map(|(_, ops)| ops)
    }

    proptest! {
        #![proptest_config(proptest::test_runner::Config::with_cases(256))]

        #[test]
        fn prop_planner_ops_conserve_partition(
            size in 1u64..(1 << 16),
            min_split in 1u64..8,
            ops in arb_ops(),
        ) {
            let mut p = Planner::new(size, min_split);
            for op in &ops {
                match *op {
                    Op::Assign(w) => {
                        if let Some(a) = p.assign(w, None) {
                            prop_assert!(a.from <= a.to && a.to <= size, "assign 范围越界");
                        }
                    }
                    Op::Claim(w, n) => {
                        if let Claim::Granted(g) = p.claim(w, claim_pos(&p, w), n) {
                            prop_assert!(g <= n, "授予不得超过请求");
                        }
                    }
                    Op::Commit(w, d) => {
                        if let Some(s) = p.segments().iter().find(|s| s.worker == Some(w)) {
                            let upto = (s.cursor + d).min(s.reserved);
                            let before = s.cursor;
                            let _ = p.commit(w, upto);
                            let after = p.segments().iter().find(|s| s.worker == Some(w)).map(|s| s.cursor);
                            if let Some(c) = after {
                                prop_assert!(c >= before, "commit 不得使 cursor 倒退");
                            }
                        }
                    }
                    Op::Release(w) => p.release(w),
                    Op::Absorb(w) => {
                        let _ = p.absorb_next(w);
                    }
                }
                check_partition(&p, size)?;
            }
            let saved = p.save();
            let resumed = Planner::resume(size, min_split, &saved);
            prop_assert!(resumed.is_ok(), "save→resume 必须可复原");
            prop_assert_eq!(resumed.unwrap().downloaded(), p.downloaded(), "resume 后进度守恒");
        }

        #[test]
        fn prop_planner_resume_then_complete(
            size in 1u64..(1 << 16),
            min_split in 1u64..8,
            cut in 1u64..(1 << 16),
        ) {
            let mut p = Planner::new(size, min_split);
            let w0: WorkerId = 0;
            let a = p.assign(w0, None);
            prop_assert!(a.is_some(), "初始分段必有可分配段");
            let claim_len = cut.min(size);
            if let Claim::Granted(g) = p.claim(w0, claim_pos(&p, w0), claim_len) {
                let s = p.segments().iter().find(|s| s.worker == Some(w0)).unwrap();
                let upto = (s.cursor + g).min(s.reserved);
                let _ = p.commit(w0, upto);
            }
            let saved = p.save();
            drop(p);
            let mut r = Planner::resume(size, min_split, &saved).expect("合法存档必可恢复");
            check_partition(&r, size)?;
            let mut steps = 0usize;
            while !r.is_complete() && steps < 512 {
                steps += 1;
                for w in 0u32..4 {
                    if !r.holds(w) {
                        let _ = r.assign(w, None);
                    }
                }
                let mut progressed = false;
                for w in 0u32..4 {
                    if r.holds(w) {
                        if let Some(s) = r.segments().iter().find(|s| s.worker == Some(w)) {
                            let n = (s.end - s.reserved).clamp(1, 1 << 16);
                            if let Claim::Granted(g) = r.claim(w, s.reserved, n) {
                                let s = r.segments().iter().find(|s| s.worker == Some(w)).unwrap();
                                let upto = (s.cursor + g).min(s.reserved);
                                if r.commit(w, upto).is_some() || g > 0 {
                                    progressed = true;
                                }
                            }
                        }
                    }
                }
                if !progressed {
                    break;
                }
            }
            check_partition(&r, size)?;
            prop_assert!(r.is_complete(), "续传后持续认领/提交必须收尾（steps={steps}）");
        }

        #[test]
        fn prop_initial_connections_bounded_and_monotone(
            size1 in 0u64..(1 << 40),
            size2 in 0u64..(1 << 40),
            max in 1u32..=128,
        ) {
            let (lo, hi) = (size1.min(size2), size1.max(size2));
            let a = initial_connections(lo, max);
            let b = initial_connections(hi, max);
            prop_assert!(a >= 1, "至少一条连接");
            prop_assert!(a <= max, "不得超过上限");
            prop_assert!(b >= a, "尺寸单调不减");
        }
    }

    fn claim_pos(p: &Planner, w: WorkerId) -> u64 {
        p.segments()
            .iter()
            .find(|s| s.worker == Some(w))
            .map(|s| s.reserved)
            .unwrap_or(u64::MAX)
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn prop_b64_engine_round_trip_identity(
        data in prop::collection::vec(any::<u8>(), 0..256)
    ) {
        use base64::Engine as _;
        let enc = base64::engine::general_purpose::STANDARD.encode(&data);
        let dec = base64::engine::general_purpose::STANDARD
            .decode(&enc)
            .expect("STANDARD 引擎输出必可自解码");
        prop_assert_eq!(enc.len() % 4, 0, "RFC4648 输出长度 4 倍数");
        prop_assert!(
            enc.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '='),
            "标准字母表 + 填充字符"
        );
        let pad = enc.chars().filter(|c| *c == '=').count();
        prop_assert!(pad < 3, "STANDARD 填充至多两位");
        if data.len() % 3 == 0 {
            prop_assert_eq!(pad, 0, "3 整除载荷无填充");
        } else {
            prop_assert_eq!(enc.len(), (data.len() / 3 + 1) * 4, "非整除块补齐一个 4 组");
        }
        prop_assert_eq!(dec, data, "encode→decode 恒等");
    }

    #[test]
    fn prop_osc52_payload_is_standard_b64_of_text(
        text in prop::collection::vec(any::<char>(), 0..60)
    ) {
        use base64::Engine as _;
        let s: String = text.into_iter().collect();
        let seq = crate::app::osc52_sequence(&s);
        let payload = seq
            .strip_prefix("\x1b]52;c;")
            .and_then(|r| r.strip_suffix('\x07'))
            .expect("OSC52 序列形态（ESC ]52;c;<payload>BEL）");
        let dec = base64::engine::general_purpose::STANDARD
            .decode(payload)
            .expect("载荷可被 STANDARD 引擎解码");
        prop_assert!(
            payload
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '='),
            "标准字母表（OSC52 终端兼容域）"
        );
        prop_assert_eq!(dec, s.as_bytes(), "载荷 == 文本 UTF-8 字节的标准 b64 编码");
    }
}

proptest! {
    #[test]
    fn prop_bt_progress_map_piece_overlap_conservation(
        files in prop::collection::vec(arb_btfile(), 0..6),
        pl in 1u32..=4096u32,
        done_raw in prop::collection::vec(0u32..96u32, 0..48),
    ) {
        let total: u64 = files.iter().map(|f| f.size).sum();
        let piece_span = u64::from(pl).max(1);
        let max_piece = total.div_ceil(piece_span) as u32;
        let done: Vec<u32> = done_raw.into_iter().filter(|&p| p < max_piece).collect();

        let mut dlg = crate::app::Dialog::blank();
        dlg.task_id = Some(7);
        dlg.bt_prog_files = files.clone();
        let mut t = crate::model::sample_task();
        t.id = 7;
        t.bt = Some(crate::model::BtTaskData {
            piece_length: pl,
            ..Default::default()
        });
        t.done_blocks = done.clone();

        let map = dlg.bt_progress_map(std::slice::from_ref(&t));
        prop_assert_eq!(map.len(), files.len(), "每快照文件恰一表项");

        let sel_ranges: Vec<(u64, u64)> = files
            .iter()
            .scan(0u64, |off, f| {
                let r = (*off, *off + f.size);
                *off = r.1;
                Some(if f.selected && f.size > 0 { Some(r) } else { None })
            })
            .flatten()
            .collect();

        for (f, (path, v)) in files.iter().zip(map.iter()) {
            prop_assert_eq!(path, &f.path, "表键 = 快照路径");
            prop_assert!(v <= &f.size, "文件行值不超过自身 size");
            if !(f.selected && f.size > 0) {
                prop_assert_eq!(v, &0u64, "未选/零长恒 0（D109④）");
            }
        }

        let per_file_sum: u64 = map.iter().map(|(_, v)| *v).sum();
        let mut done_u = done.clone();
        done_u.sort_unstable();
        done_u.dedup();
        let per_piece_sum: u64 = done_u
            .iter()
            .map(|&p| {
                let ps = u64::from(p) * piece_span;
                let pe = ps + piece_span;
                sel_ranges
                    .iter()
                    .map(|&(s, e)| pe.min(e).saturating_sub(ps.max(s)))
                    .sum::<u64>()
            })
            .sum();
        prop_assert_eq!(
            per_file_sum, per_piece_sum,
            "Σ 文件行 = Σ piece 与选中并集交集（几何守恒）"
        );

        let sel_total: u64 = files.iter().filter(|f| f.selected).map(|f| f.size).sum();
        prop_assert!(per_file_sum <= sel_total, "不得超过选中总字节");
    }

    #[test]
    fn prop_bt_progress_map_done_order_and_dup_invariant(
        files in prop::collection::vec(arb_btfile(), 0..5),
        pl in 1u32..=4096u32,
        done in prop::collection::vec(0u32..64u32, 0..32),
    ) {
        let mut dlg = crate::app::Dialog::blank();
        dlg.task_id = Some(9);
        dlg.bt_prog_files = files.clone();
        let mut t = crate::model::sample_task();
        t.id = 9;
        t.bt = Some(crate::model::BtTaskData {
            piece_length: pl,
            ..Default::default()
        });

        t.done_blocks = done.clone();
        let map_a = dlg.bt_progress_map(std::slice::from_ref(&t));
        t.done_blocks = done.iter().rev().copied().collect();
        let map_b = dlg.bt_progress_map(std::slice::from_ref(&t));
        prop_assert_eq!(&map_a, &map_b, "done 乱序不变（函数内 sort+dedup）");
        let mut dup = done.clone();
        dup.extend_from_slice(&done);
        t.done_blocks = dup;
        let map_c = dlg.bt_progress_map(std::slice::from_ref(&t));
        prop_assert_eq!(&map_a, &map_c, "done 重复项不变");
    }

    #[test]
    fn prop_bt_dir_selected_size_prefix_filter_and_monotone(
        entries in prop::collection::vec(
            (0usize..3usize, 0usize..3usize, 0u64..1024, any::<bool>())
                .prop_map(|(d, f, size, selected)| BtFile {
                    path: format!("d{d}/sub{d}/f{f}"),
                    size,
                    selected,
                })
                .no_shrink(),
            1..8,
        ),
        dir_idx in 0usize..3usize,
    ) {
        let mut dlg = crate::app::Dialog::blank();
        dlg.bt_prog_files = entries.clone();
        let dir = format!("d{dir_idx}");
        let prefix = format!("{dir}/");
        let expected: u64 = entries
            .iter()
            .filter(|f| f.selected && f.path.starts_with(&prefix))
            .map(|f| f.size)
            .sum();
        prop_assert_eq!(
            dlg.bt_dir_selected_size(&dir),
            expected,
            "目录分母 = 子树选中文件 size 合计（D109⑤）"
        );
        let child = format!("{dir}/sub{dir_idx}");
        prop_assert!(
            dlg.bt_dir_selected_size(&child) <= dlg.bt_dir_selected_size(&dir),
            "子树分母不超过父树"
        );
        prop_assert_eq!(
            dlg.bt_dir_selected_size(&format!("{dir}/nofile")),
            0,
            "空子树分母 0（渲染层空分母臂）"
        );
        prop_assert_eq!(dlg.bt_dir_selected_size("f0"), 0, "文件路径非目录前缀 → 0");
    }
}

proptest! {
    #[test]
    fn prop_cookie_header_normalization_idempotent(
        lines in prop::collection::vec("[^\r\n]{0,20}", 0..8),
    ) {
        let raw = lines.join("\n");
        let once = cookie_header_value(&raw);
        let twice = cookie_header_value(once.as_deref().unwrap_or(""));
        prop_assert_eq!(&twice, &once, "Cookies 装配归一幂等（装配点单源，FR-05 请求级头）");
        if let Some(v) = &once {
            prop_assert!(!v.is_empty(), "Some 臂非空");
            prop_assert!(
                v.split("; ").all(|seg| !seg.trim().is_empty()),
                "分段全非空（空行/空白行已被剔除）"
            );
        }
    }

    #[test]
    fn prop_content_range_round_trip(
        a in 0u64..(1u64 << 40),
        span in 0u64..(1u64 << 40),
        total in prop::option::of(0u64..(1u64 << 40)),
    ) {
        let b = a.saturating_add(span);
        let raw = match total {
            Some(t) => format!("bytes {a}-{b}/{t}"),
            None => format!("bytes {a}-{b}/*"),
        };
        let mut h = HeaderMap::new();
        h.insert(CONTENT_RANGE, HeaderValue::from_str(&raw).expect("合法头值"));
        prop_assert_eq!(
            parse_content_range(&h).expect("规范 Content-Range 必解析成功"),
            (a, b, total),
            "Content-Range 往返（分段恢复探测的解析契约）"
        );
    }
}

proptest! {
    #[test]
    fn prop_ml_set_text_round_trip(
        lines in prop::collection::vec(ml_printable_line(), 0..12),
    ) {
        let raw = lines.join("\n");
        let empty_in = raw.is_empty();
        let blank_in = raw.trim().is_empty();
        let mut b = MultiLineBuf::new();
        b.set_text(&raw);
        prop_assert_eq!(b.is_buffer_empty(), empty_in, "空缓冲 ⇔ 输入为空");
        prop_assert_eq!(b.trim_lines().is_empty(), blank_in, "全空白 ⇔ trim 后无行");
        prop_assert_eq!(b.text(), raw, "set_text 原文逐字保留（可打印 + 换行域）");
    }

    #[test]
    fn prop_ml_edit_stream_invariants(
        seed in prop::collection::vec(ml_printable_line(), 0..6),
        ops in prop::collection::vec(ml_op(), 0..40),
        wrap in prop::bool::ANY,
    ) {
        let mut b = ml_buf_from(&seed, wrap, 17);
        for op in ops {
            let total = ml_total_chars(&b);
            let nlines = b.lines.len();
            match op {
                MlOp::Ins(c) => {
                    b.insert_char(c);
                    prop_assert_eq!(ml_total_chars(&b), total + 1, "插入恰增一字符");
                }
                MlOp::Back => {
                    b.backspace();
                    let now = ml_total_chars(&b);
                    prop_assert!(now == total || now + 1 == total, "退格总量至多减一");
                }
                MlOp::Del => {
                    b.delete();
                    let now = ml_total_chars(&b);
                    prop_assert!(now == total || now + 1 == total, "删除总量至多减一");
                }
                MlOp::Nl => {
                    let accepted = b.newline();
                    prop_assert_eq!(accepted, nlines < MULTI_MAX_LINES, "上限内换行必受理");
                    if accepted {
                        prop_assert_eq!(b.lines.len(), nlines + 1, "受理换行增一行");
                        prop_assert_eq!(ml_total_chars(&b), total, "换行不增减字符");
                    }
                }
                MlOp::Left | MlOp::Right => {
                    if matches!(op, MlOp::Left) {
                        b.left();
                    } else {
                        b.right();
                    }
                    prop_assert_eq!(b.lines.len(), nlines, "左右移动不变行集");
                    prop_assert_eq!(ml_total_chars(&b), total, "左右移动不增减字符");
                }
                MlOp::Up => {
                    b.up();
                    prop_assert_eq!(b.lines.len(), nlines, "上移不变行集");
                    prop_assert_eq!(ml_total_chars(&b), total, "上移不增减字符");
                }
                MlOp::Down => {
                    b.down();
                    prop_assert_eq!(b.lines.len(), nlines, "下移不变行集");
                    prop_assert_eq!(ml_total_chars(&b), total, "下移不增减字符");
                }
                MlOp::Home | MlOp::End => {
                    if matches!(op, MlOp::Home) {
                        b.to_first();
                    } else {
                        b.to_last();
                    }
                    prop_assert_eq!(b.lines.len(), nlines, "Home/End 不变行集");
                    prop_assert_eq!(ml_total_chars(&b), total, "Home/End 不增减字符");
                }
            }
            prop_assert!(!b.lines.is_empty(), "缓冲恒非空");
            prop_assert!(b.lines.len() <= MULTI_MAX_LINES, "行数恒不越上限");
            prop_assert!(b.row < b.lines.len(), "row 恒在界内");
            prop_assert!(b.line().cursor <= b.line().len_chars(), "光标恒不越当行长");
        }
    }

    #[test]
    fn prop_ml_nav_row_walk_terminates(
        lines in prop::collection::vec(ml_printable_line(), 1..10),
        wrap in prop::bool::ANY,
        tw in 1usize..30,
    ) {
        let mut b = ml_buf_from(&lines, wrap, tw);
        b.to_last();
        let rows_len = if wrap {
            b.wrap_rows(tw).len()
        } else {
            b.nowrap_rows().len()
        };
        let mut guard = 0usize;
        while ml_visual_row(&b, wrap, tw) > 0 {
            b.up();
            guard += 1;
            prop_assert!(guard <= rows_len, "up 视觉行单调收敛，步数不超过视觉行数");
        }
        prop_assert_eq!(ml_visual_row(&b, wrap, tw), 0, "up 族达顶");
        b.to_first();
        prop_assert_eq!(ml_visual_row(&b, wrap, tw), 0, "to_first 落顶行");
        while ml_visual_row(&b, wrap, tw) + 1 < rows_len {
            b.down();
            guard += 1;
            prop_assert!(guard <= 2 * rows_len, "down 族步数有界");
        }
        prop_assert_eq!(ml_visual_row(&b, wrap, tw), rows_len - 1, "down 族达底");
        prop_assert!(guard <= 2 * rows_len, "全程步数有界");
    }

    #[test]
    fn prop_ml_click_nowrap_restores_cursor(
        lines in prop::collection::vec(ml_click_line(), 1..8),
    ) {
        let mut b = ml_buf_from(&lines, false, 40);
        b.to_last();
        let (row, vcol) = b.cursor_visual_nowrap();
        b.view_x = 0;
        let (want_row, want_cur) = (b.row, b.line().cursor);
        b.click_at_nowrap(row, vcol as u16, 0);
        prop_assert_eq!(b.row, want_row, "nowrap 点击行还原");
        prop_assert_eq!(b.line().cursor, want_cur, "nowrap 点击列还原（中点分派互逆）");
    }

    #[test]
    fn prop_ml_click_wrap_segment_edges(
        lines in prop::collection::vec(ml_click_line(), 1..8),
        tw in 1usize..30,
        pick in 0usize..16,
    ) {
        let mut b = ml_buf_from(&lines, true, tw);
        let rows = b.wrap_rows(tw);
        let ri = pick % rows.len();
        let (li, s, n) = rows[ri];
        let seg_w: usize = b.lines[li]
            .value
            .chars()
            .skip(s)
            .take(n)
            .map(|c| w(&c.to_string()))
            .sum();
        b.click_at(tw, ri, 0, 0);
        prop_assert_eq!(b.row, li, "段首点击落宿主行");
        prop_assert_eq!(b.lines[li].cursor, s, "段首点击落段首字符");
        b.click_at(tw, ri, (seg_w + 4) as u16, 0);
        prop_assert_eq!(b.lines[li].cursor, s + n, "越段尾点击落段尾游标");
    }

    #[test]
    fn prop_ml_click_wrap_restores_interior_cursor(
        lines in prop::collection::vec(ml_click_line(), 1..8),
        tw in 2usize..26,
        li_pick in 0usize..10,
        col_pick in 0usize..28,
    ) {
        let mut b = ml_buf_from(&lines, true, tw);
        let li = li_pick % b.lines.len();
        let len = b.lines[li].len_chars();
        let c = col_pick % (len + 1);
        b.row = li;
        b.lines[li].set_cursor(c);
        let rows = b.wrap_rows(tw);
        let seg = rows
            .iter()
            .copied()
            .find(|&(l, s, n)| l == li && c >= s && c < s + n);
        prop_assume!(seg.is_some(), "仅覆盖段内光标（段界与行尾位由段首段尾属性承载）");
        let (li_seg, s, n_seg) = seg.expect("段内光标必命中");
        prop_assume!(c < tw, "排除渲染钳制位（vcol 被 min 收口的段）");
        let ri_of = rows
            .iter()
            .copied()
            .position(|r| r == (li_seg, s, n_seg))
            .expect("段在 rows 中");
        b.view = 0;
        let (ri_v, vcol) = b.cursor_visual(tw);
        prop_assert_eq!(ri_v, ri_of, "cursor_visual 锚定段所在视觉行");
        b.click_at(tw, ri_v, vcol, 0);
        prop_assert_eq!(b.row, li, "wrap 段内点击还原宿主行");
        prop_assert_eq!(b.lines[li].cursor, c, "wrap 段内点击还原游标（中点分派互逆）");
    }

    #[test]
    fn prop_ml_wrap_rows_partition(
        lines in prop::collection::vec(ml_printable_line(), 0..10),
        tw in 1usize..30,
    ) {
        let b = ml_buf_from(&lines, true, tw);
        let rows = b.wrap_rows(tw);
        prop_assert!(!rows.is_empty(), "空缓冲至少一行（兜底段）");
        for (li, l) in b.lines.iter().enumerate() {
            let segs: Vec<(usize, usize)> = rows
                .iter()
                .filter(|(rli, _, _)| rli == &li)
                .map(|&(_, s, n)| (s, n))
                .collect();
            if l.value.is_empty() {
                prop_assert_eq!(segs, vec![(0, 0)], "空行恰一零长段");
            } else {
                let chars: Vec<char> = l.value.chars().collect();
                let mut at = 0usize;
                for (s, n) in segs {
                    prop_assert!(s >= at, "段起点不回退（无重叠）");
                    for gap in &chars[at..s] {
                        prop_assert_eq!(*gap, ' ', "段间被丢弃的仅是断行空格");
                    }
                    prop_assert!(n >= 1, "非空行段长恒正");
                    at = s + n;
                }
                prop_assert_eq!(at, l.len_chars(), "末段收于行尾");
            }
        }
    }

    #[test]
    fn prop_ml_cursor_visual_within_bounds(
        lines in prop::collection::vec(ml_printable_line(), 0..8),
        tw in 1usize..24,
        wrap in prop::bool::ANY,
    ) {
        let mut b = ml_buf_from(&lines, wrap, tw);
        b.to_last();
        let wrap_rows = b.wrap_rows(tw);
        let (ri, vcol) = b.cursor_visual(tw);
        prop_assert!(ri < wrap_rows.len(), "wrap 视觉行号在界内");
        prop_assert!((vcol as usize) < tw, "wrap 视觉列号小于窗宽");
        let (rn, vn) = b.cursor_visual_nowrap();
        prop_assert!(rn < b.lines.len(), "nowrap 行号在界内");
        prop_assert!(vn <= b.nowrap_content_w(), "nowrap 列号不越内容宽");
    }

    #[test]
    fn prop_ml_scroll_clamp_and_round_trip(
        lines in prop::collection::vec(ml_printable_line(), 1..24),
        vis in 1usize..9,
        n in 0usize..200,
    ) {
        let mut b = ml_buf_from(&lines, true, 20);
        let total = b.wrap_rows(20).len();
        b.max_scroll = total.saturating_sub(vis);
        b.scroll_down(n);
        prop_assert_eq!(b.view, n.min(b.max_scroll), "下滚钳制 max_scroll");
        prop_assert!(!b.follow, "滚动解除跟随");
        b.scroll_up(n);
        prop_assert_eq!(b.view, 0, "下滚后上滚还原");
        b.scroll_to(n);
        prop_assert_eq!(b.view, n.min(b.max_scroll), "绝对定位钳制");
        b.scroll_to(0);
        prop_assert_eq!(b.view, 0, "归位零");
    }

    #[test]
    fn prop_ml_scroll_x_clamp_and_round_trip(
        lines in prop::collection::vec(ml_printable_line(), 1..6),
        tw in 1usize..12,
        n in 0usize..300,
    ) {
        let mut b = ml_buf_from(&lines, false, tw);
        b.max_scroll_x = b.nowrap_content_w().saturating_sub(tw);
        b.scroll_by_x(n as i32);
        prop_assert_eq!(b.view_x, n.min(b.max_scroll_x), "右滚钳制 max_scroll_x");
        prop_assert!(!b.follow, "滚动解除跟随");
        b.scroll_by_x(-(n as i32));
        prop_assert_eq!(b.view_x, 0, "右滚后左滚还原");
        b.scroll_x_to(n);
        prop_assert_eq!(b.view_x, n.min(b.max_scroll_x), "绝对定位钳制");
    }

    #[test]
    fn prop_ml_trim_lines_matches_oracle(
        lines in prop::collection::vec(ml_printable_line(), 0..10),
    ) {
        let mut b = MultiLineBuf::new();
        b.set_text(&lines.join("\n"));
        let oracle: Vec<String> = lines
            .iter()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        prop_assert_eq!(b.trim_lines(), oracle, "trim_lines = 逐行 trim + 滤空");
    }

    #[test]
    fn prop_ml_line_cap_enforced(
        lines in prop::collection::vec(ml_printable_line(), 1..90),
    ) {
        let mut b = MultiLineBuf::new();
        b.set_text(&lines.join("\n"));
        prop_assert_eq!(b.lines.len(), lines.len().min(MULTI_MAX_LINES), "建缓冲行数钳制");
        if lines.len() > MULTI_MAX_LINES {
            let want = lines[..MULTI_MAX_LINES].join("\n");
            prop_assert_eq!(b.text(), want, "超限段截断保留前 64 行原文");
        }
        while b.newline() {}
        prop_assert_eq!(b.lines.len(), MULTI_MAX_LINES, "newline 补齐到上限后拒绝");
    }

    #[test]
    fn prop_ml_no_control_chars_survive(
        s in r"[\x00-\x{10FFFF}]{0,40}",
    ) {
        let mut b = MultiLineBuf::new();
        b.set_text(&s);
        let clean = b.text();
        prop_assert!(
            clean.chars().all(|c| c == '\n' || !c.is_control()),
            "入库文本仅允许换行一类控制符"
        );
        let mut live = MultiLineBuf::new();
        live.insert_str(&s);
        prop_assert!(
            live.text().chars().all(|c| c == '\n' || !c.is_control()),
            "insert_str 同口径净化"
        );
    }
}
