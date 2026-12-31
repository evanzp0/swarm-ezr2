#![allow(missing_docs)]
#![allow(clippy::multiple_crate_versions)]
#![allow(clippy::pedantic)]
#![allow(clippy::nursery)]
#![allow(
    clippy::cognitive_complexity,
    clippy::too_many_lines,
    clippy::too_many_arguments
)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]
#![allow(dead_code)]
#![allow(clippy::duplicate_mod)]
#![allow(unused_imports)]
#[path = "../../src/model/speed.rs"]
mod speed;

use std::thread::sleep;
use std::time::{Duration, Instant};

use speed::{SpeedWindow, WINDOW};

#[test]
fn evict_keeps_two_sample_baseline_when_len_eq_two() {
    let base = Instant::now();
    let mut w = SpeedWindow::new();
    w.push(base, 0);
    w.push(base, 100);
    sleep(WINDOW + Duration::from_millis(200));
    let r = w.rate();
    assert!(
        r > 0.0,
        "len==2 时必须保留差分基准（mutant >= 2 提前剪枝 → rate 退化为 0）；实际 {r}"
    );
}
