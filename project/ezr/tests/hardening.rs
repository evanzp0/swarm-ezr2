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
#[path = "hardening/bt.rs"]
mod bt;
#[path = "hardening/bt_vocab_hard.rs"]
mod bt_vocab_hard;
#[path = "hardening/checksum_hard.rs"]
mod checksum_hard;
#[path = "hardening/chunk_plan_hard.rs"]
mod chunk_plan_hard;
#[path = "hardening/config_fallback.rs"]
mod config_fallback;
#[path = "hardening/engine_rate_hard.rs"]
mod engine_rate_hard;
#[path = "hardening/model/mod.rs"]
mod model;
#[path = "hardening/namegen_hard.rs"]
mod namegen_hard;
#[path = "hardening/planner_hard.rs"]
mod planner_hard;
#[path = "hardening/speed_evict.rs"]
mod speed_evict;
#[path = "hardening/speed_window.rs"]
mod speed_window;
#[path = "hardening/timefmt_hard.rs"]
mod timefmt_hard;
