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

pub mod bencode;
pub mod dht;
pub mod engine;
pub mod error;
pub mod hashfetch;
pub mod holepunch;
pub mod listen;
pub mod lsd;
pub mod magnet;
pub mod merkle;
pub mod metainfo;
pub mod metasession;
pub mod mktorrent;
pub mod model;
pub mod natpmp;
pub mod peer;
pub mod peer_id;
pub mod pieces;
#[cfg(test)]
mod property_tests;
pub mod proxy;
pub mod superseed;
#[cfg(test)]
pub(crate) mod testutil;
pub mod throttle;
pub mod tracker;
pub mod tunables;
pub mod upnp;
pub mod utp;
pub mod utp_hub;
pub mod webrtc;

pub use error::BtError;
pub use tunables::BtTunables;

pub const REQUEST_BLOCK_LEN: u32 = 16 * 1024;
