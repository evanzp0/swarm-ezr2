use std::collections::{BTreeMap, VecDeque};

pub const ST_DATA: u8 = 0;
pub const ST_FIN: u8 = 1;
pub const ST_STATE: u8 = 2;
pub const ST_RESET: u8 = 3;
pub const ST_SYN: u8 = 4;

pub const UTP_VERSION: u8 = 1;
pub const HEADER_LEN: usize = 20;
pub const ACK_MASK: u16 = 0xFFFF;

const TARGET_DELAY_MS: i64 = 100;
const GAIN_FACTOR: i64 = 3000;
pub const LOSS_MULTIPLIER: i64 = 50;
pub const MIN_RTO_MS: u64 = 500;
const SYN_RESENDS: u32 = 2;
const FIN_RESENDS: u32 = 2;
const NUM_RESENDS: u32 = 3;
const CONNECT_TIMEOUT_MS: u64 = 3000;
const DUP_ACK_LIMIT: u32 = 3;
pub const MTU: usize = 1010;
const RECV_BUFFER_CAP: usize = 1024 * 1024;
const MAX_REORDER: usize = 32;
const KEEPALIVE_MS: u64 = 20_000;
const IDLE_CLOSE_MS: u64 = 60_000;
const MAX_EXTENSIONS_SKIP: usize = 64;
pub const EXT_NO_EXTENSION: u8 = 0;
pub const EXT_SACK: u8 = 1;
pub const EXT_CLOSE_REASON: u8 = 3;
const ETHERNET_MTU: usize = 1500;
const IPV4_HEADER: usize = 20;
const UDP_HEADER: usize = 8;
pub const MTU_FLOOR_INIT: usize = 576 - IPV4_HEADER - UDP_HEADER;
pub const MTU_CEILING_INIT: usize = ETHERNET_MTU - IPV4_HEADER - UDP_HEADER;
const MAX_TIMEOUT_MS: u64 = 60_000;
const TIMEOUT_BACKOFF_CAP_NUM: u32 = 7;
const FAST_RESEND_CANDIDATES: usize = 5;
const SLIDING_FIXED_POINT: i64 = 64;
const SLIDING_INVERTED_GAIN: i32 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UtpHeader {
    pub ptype: u8,
    pub conn_id: u16,
    pub ts_micros: u32,
    pub ts_diff_micros: u32,
    pub wnd_size: u32,
    pub seq_nr: u16,
    pub ack_nr: u16,
}

#[must_use]
pub fn seq_lt(a: u16, b: u16) -> bool {
    (a.wrapping_sub(b) & ACK_MASK) > ACK_MASK / 2
}

#[must_use]
pub fn seq_diff(a: u16, b: u16) -> u16 {
    a.wrapping_sub(b) & ACK_MASK
}

#[must_use]
pub fn encode_packet(h: &UtpHeader, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEADER_LEN + payload.len());
    out.push((h.ptype << 4) | UTP_VERSION);
    out.push(0);
    out.extend_from_slice(&h.conn_id.to_be_bytes());
    out.extend_from_slice(&h.ts_micros.to_be_bytes());
    out.extend_from_slice(&h.ts_diff_micros.to_be_bytes());
    out.extend_from_slice(&h.wnd_size.to_be_bytes());
    out.extend_from_slice(&h.seq_nr.to_be_bytes());
    out.extend_from_slice(&h.ack_nr.to_be_bytes());
    out.extend_from_slice(payload);
    out
}

#[must_use]
pub fn decode_packet(buf: &[u8]) -> Option<(UtpHeader, &[u8])> {
    if buf.len() < HEADER_LEN {
        return None;
    }
    let type_ver = buf[0];
    if type_ver & 0x0F != UTP_VERSION {
        return None;
    }
    let ptype = type_ver >> 4;
    if ptype > ST_SYN {
        return None;
    }
    let mut ext = buf[1];
    let mut idx = HEADER_LEN;
    let mut skips = 0usize;
    while ext != 0 {
        if buf.len() < idx + 2 || skips >= MAX_EXTENSIONS_SKIP {
            return None;
        }
        let len = buf[idx + 1] as usize;
        let next = buf[idx];
        idx += 2 + len;
        if buf.len() < idx {
            return None;
        }
        ext = next;
        skips += 1;
    }
    let h = UtpHeader {
        ptype,
        conn_id: u16::from_be_bytes([buf[2], buf[3]]),
        ts_micros: u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]),
        ts_diff_micros: u32::from_be_bytes([buf[8], buf[9], buf[10], buf[11]]),
        wnd_size: u32::from_be_bytes([buf[12], buf[13], buf[14], buf[15]]),
        seq_nr: u16::from_be_bytes([buf[16], buf[17]]),
        ack_nr: u16::from_be_bytes([buf[18], buf[19]]),
    };
    Some((h, &buf[idx..]))
}

#[derive(Debug, PartialEq, Eq)]
pub struct DecodedPacket<'a> {
    pub header: UtpHeader,
    pub sack: Option<&'a [u8]>,
    pub payload: &'a [u8],
}

#[must_use]
pub fn decode_packet_full(buf: &[u8]) -> Option<DecodedPacket<'_>> {
    if buf.len() < HEADER_LEN {
        return None;
    }
    let type_ver = buf[0];
    if type_ver & 0x0F != UTP_VERSION {
        return None;
    }
    let ptype = type_ver >> 4;
    if ptype > ST_SYN {
        return None;
    }
    let mut ext = buf[1];
    let mut idx = HEADER_LEN;
    let mut sack: Option<&[u8]> = None;
    let mut skips = 0usize;
    while ext != 0 {
        if buf.len() < idx + 2 || skips >= MAX_EXTENSIONS_SKIP {
            return None;
        }
        let len = buf[idx + 1] as usize;
        let next = buf[idx];
        let data_start = idx + 2;
        idx = data_start + len;
        if buf.len() < idx {
            return None;
        }
        if ext == EXT_SACK && len > 0 {
            sack = Some(&buf[data_start..idx]);
        }
        ext = next;
        skips += 1;
    }
    let (h, payload) = decode_packet(buf)?;
    Some(DecodedPacket {
        header: h,
        sack,
        payload,
    })
}

#[must_use]
pub fn encode_packet_sack(h: &UtpHeader, payload: &[u8], sack_bits: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEADER_LEN + 2 + sack_bits.len() + payload.len());
    out.push((h.ptype << 4) | UTP_VERSION);
    out.push(EXT_SACK);
    out.extend_from_slice(&h.conn_id.to_be_bytes());
    out.extend_from_slice(&h.ts_micros.to_be_bytes());
    out.extend_from_slice(&h.ts_diff_micros.to_be_bytes());
    out.extend_from_slice(&h.wnd_size.to_be_bytes());
    out.extend_from_slice(&h.seq_nr.to_be_bytes());
    out.extend_from_slice(&h.ack_nr.to_be_bytes());
    out.push(EXT_NO_EXTENSION);
    out.push(sack_bits.len() as u8);
    out.extend_from_slice(sack_bits);
    out.extend_from_slice(payload);
    out
}

#[derive(Default)]
pub struct SlidingAverage {
    mean: i64,
    avg_dev: i64,
    num_samples: i32,
}

impl SlidingAverage {
    pub fn add_sample(&mut self, sample: i32) {
        let mut s = i64::from(sample);
        let clamp_high = i64::from(i32::MAX) / SLIDING_FIXED_POINT / 4;
        let clamp_low = i64::from(i32::MIN) / SLIDING_FIXED_POINT / 4;
        if s >= clamp_high {
            s = clamp_high;
        } else if s <= clamp_low {
            s = clamp_low;
        } else {
            s *= SLIDING_FIXED_POINT;
        }
        let deviation = if self.num_samples > 0 {
            (self.mean - s).abs()
        } else {
            0
        };
        if self.num_samples < SLIDING_INVERTED_GAIN {
            self.num_samples += 1;
        }
        self.mean += (s - self.mean) / i64::from(self.num_samples);
        if self.num_samples > 1 {
            self.avg_dev += (deviation - self.avg_dev) / i64::from(self.num_samples - 1);
        }
    }

    #[must_use]
    pub fn mean(&self) -> i32 {
        if self.num_samples > 0 {
            i32::try_from((self.mean + 32) / SLIDING_FIXED_POINT).unwrap_or(i32::MAX)
        } else {
            0
        }
    }

    #[must_use]
    pub fn avg_deviation(&self) -> i32 {
        if self.num_samples > 1 {
            i32::try_from((self.avg_dev + 32) / SLIDING_FIXED_POINT).unwrap_or(i32::MAX)
        } else {
            0
        }
    }

    #[must_use]
    pub fn num_samples(&self) -> i32 {
        self.num_samples
    }
}

const HISTORY_SIZE: usize = 20;
const HISTORY_STEP_MS: u64 = 60_000;
const HISTORY_STEP_MIN_SAMPLES: u16 = 120;
const HISTORY_NOT_INITIALIZED: u16 = 0xFFFF;
const DRIFT_COMPENSATION_LIMIT: i32 = 10_000;
const DELAY_RING_LEN: usize = 3;

#[must_use]
pub fn cmp_lt_wrap_u32(a: u32, b: u32) -> bool {
    a != b && a.wrapping_sub(b) > u32::MAX / 2
}

pub struct TimestampHistory {
    history: [u32; HISTORY_SIZE],
    base: u32,
    index: usize,
    num_samples: u16,
}

impl Default for TimestampHistory {
    fn default() -> Self {
        Self {
            history: [0; HISTORY_SIZE],
            base: 0,
            index: 0,
            num_samples: HISTORY_NOT_INITIALIZED,
        }
    }
}

impl TimestampHistory {
    #[must_use]
    pub fn initialized(&self) -> bool {
        self.num_samples != HISTORY_NOT_INITIALIZED
    }

    pub fn add_sample(&mut self, sample: u32, step: bool) -> u32 {
        if !self.initialized() {
            self.history.fill(sample);
            self.base = sample;
            self.num_samples = 0;
        }
        if self.num_samples < 0xFFFE {
            self.num_samples += 1;
        }
        if cmp_lt_wrap_u32(sample, self.base) {
            self.base = sample;
            self.history[self.index] = sample;
        } else if cmp_lt_wrap_u32(sample, self.history[self.index]) {
            self.history[self.index] = sample;
        }
        let ret = sample.wrapping_sub(self.base);
        if step && self.num_samples > HISTORY_STEP_MIN_SAMPLES {
            self.num_samples = 0;
            self.index = (self.index + 1) % HISTORY_SIZE;
            self.history[self.index] = sample;
            self.base = sample;
            for &h in &self.history {
                if cmp_lt_wrap_u32(h, self.base) {
                    self.base = h;
                }
            }
        }
        ret
    }

    #[must_use]
    pub fn base(&self) -> u32 {
        self.base
    }

    pub fn adjust_base(&mut self, change: i32) {
        self.base = self.base.wrapping_add_signed(change);
        for h in &mut self.history {
            if cmp_lt_wrap_u32(*h, self.base) {
                *h = self.base;
            }
        }
    }
}

pub struct LedbatOutcome {
    pub new_cwnd: i64,
    pub exit_slow_start: bool,
    pub new_ssthres: i32,
}

#[must_use]
pub fn ledbat_adjust(
    acked_bytes: i32,
    delay_micros: i64,
    in_flight: i32,
    cwnd: i64,
    slow_start: bool,
    ssthres: i32,
    mtu: usize,
) -> LedbatOutcome {
    let target = TARGET_DELAY_MS * 1000;
    let in_flight = in_flight.max(1);
    let acked = i64::from(acked_bytes.max(0));
    let window_factor = ((acked * (1 << 16)) / i64::from(in_flight)).min(1 << 16);
    let delay_factor = ((target - delay_micros).clamp(0, target) * (1 << 16)) / target;
    let linear_gain = ((window_factor * delay_factor) >> 16) * GAIN_FACTOR;
    let mut exit_slow_start = false;
    let scaled_gain;
    let mut new_ssthres = ssthres;
    if delay_micros >= target {
        if slow_start {
            exit_slow_start = true;
            new_ssthres = i32::try_from(cwnd >> 16).unwrap_or(i32::MAX);
        }
        scaled_gain = 0;
    } else {
        let exponential_gain = acked * (1 << 16);
        if slow_start {
            if ssthres != 0 && ((cwnd + exponential_gain) >> 16) > i64::from(ssthres) {
                exit_slow_start = true;
                scaled_gain = linear_gain;
            } else {
                scaled_gain = exponential_gain.max(linear_gain);
            }
        } else {
            scaled_gain = linear_gain;
        }
    }
    let mtu_fixed = i64::from(mtu as u32) * (1 << 16);
    let next = cwnd.saturating_add(scaled_gain);
    let new_cwnd = if next < mtu_fixed { mtu_fixed } else { next };
    LedbatOutcome {
        new_cwnd,
        exit_slow_start,
        new_ssthres,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UtpError {
    Reset,
    Timeout,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UtpRole {
    Initiator,
    Responder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UtpPhase {
    SynSent,
    Connected,
    FinSent,
    Closed,
}

struct OutPacket {
    seq: u16,
    is_fin: bool,
    is_probe: bool,
    payload: Vec<u8>,
    sent_at: u64,
}

struct NaglePacket {
    seq: u16,
    payload: Vec<u8>,
    allocated: usize,
}

#[derive(Default)]
pub struct CoreEffects {
    pub datagrams: Vec<Vec<u8>>,
    pub data: Vec<Vec<u8>>,
    pub established: bool,
    pub eof: bool,
    pub fin_acked: bool,
    pub error: Option<UtpError>,
    pub window_opened: bool,
}

pub struct UtpCore {
    pub role: UtpRole,
    pub recv_id: u16,
    pub send_id: u16,
    pub phase: UtpPhase,
    seq_nr: u16,
    acked_seq_nr: u16,
    ack_nr: u16,
    outbuf: VecDeque<OutPacket>,
    write_buf: VecDeque<u8>,
    write_eof: bool,
    fin_seq: Option<u16>,
    fin_acked: bool,
    reorder: BTreeMap<u16, Vec<u8>>,
    in_eof_seq: Option<u16>,
    delivered_eof: bool,
    cwnd: i64,
    ssthres: i32,
    slow_start: bool,
    adv_wnd: u32,
    in_flight: usize,
    rto_ms: u64,
    num_timeouts: u32,
    dup_acks: u32,
    confirmed: bool,
    reply_micro: u32,
    delay_hist: TimestampHistory,
    their_delay_hist: TimestampHistory,
    delay_sample_ring: [u32; DELAY_RING_LEN],
    delay_sample_idx: usize,
    last_history_step_ms: u64,
    send_delay: i32,
    recv_delay: i32,
    last_recv_ms: u64,
    last_send_ms: u64,
    now_ms: u64,
    mtu_floor: usize,
    mtu_ceiling: usize,
    mtu: usize,
    mtu_seq: u16,
    fast_resend_seq: u16,
    rtt_avg: SlidingAverage,
    nagle: bool,
    nagle_packet: Option<NaglePacket>,
    nagle_seq_nr: u16,
}

impl UtpCore {
    #[must_use]
    pub fn connect(now_ms: u64, conn_id_recv: u16, ts_micros: u32) -> (Self, Vec<Vec<u8>>) {
        let mut core = Self {
            role: UtpRole::Initiator,
            recv_id: conn_id_recv,
            send_id: conn_id_recv.wrapping_add(1),
            phase: UtpPhase::SynSent,
            seq_nr: 1,
            acked_seq_nr: 0,
            ack_nr: 0,
            outbuf: VecDeque::new(),
            write_buf: VecDeque::new(),
            write_eof: false,
            fin_seq: None,
            fin_acked: false,
            reorder: BTreeMap::new(),
            in_eof_seq: None,
            delivered_eof: false,
            cwnd: i64::from(MTU as u32) * (1 << 16),
            ssthres: 0,
            slow_start: true,
            adv_wnd: 0,
            in_flight: 0,
            rto_ms: CONNECT_TIMEOUT_MS,
            num_timeouts: 0,
            dup_acks: 0,
            confirmed: false,
            reply_micro: 0,
            delay_hist: TimestampHistory::default(),
            their_delay_hist: TimestampHistory::default(),
            delay_sample_ring: [u32::MAX; DELAY_RING_LEN],
            delay_sample_idx: 0,
            last_history_step_ms: now_ms,
            send_delay: 0,
            recv_delay: 0,
            last_recv_ms: now_ms,
            last_send_ms: now_ms,
            now_ms,
            mtu_floor: MTU_FLOOR_INIT,
            mtu_ceiling: MTU_CEILING_INIT,
            mtu: MTU,
            mtu_seq: 0,
            fast_resend_seq: 1,
            rtt_avg: SlidingAverage::default(),
            nagle: true,
            nagle_packet: None,
            nagle_seq_nr: 0,
        };
        core.outbuf.push_back(OutPacket {
            seq: core.seq_nr,
            is_fin: false,
            is_probe: false,
            payload: Vec::new(),
            sent_at: now_ms,
        });
        core.seq_nr = core.seq_nr.wrapping_add(1);
        core.in_flight += HEADER_LEN;
        let syn = UtpHeader {
            ptype: ST_SYN,
            conn_id: core.recv_id,
            ts_micros,
            ts_diff_micros: 0,
            wnd_size: RECV_BUFFER_CAP as u32,
            seq_nr: 1,
            ack_nr: 0,
        };
        (core, vec![encode_packet(&syn, &[])])
    }

    #[must_use]
    pub fn accept(syn: &UtpHeader, now_ms: u64, ts_micros: u32) -> (Self, Vec<Vec<u8>>) {
        let start_seq = start_seq_from(syn);
        let reply = if syn.ts_micros != 0 {
            now_micros(now_ms).wrapping_sub(syn.ts_micros)
        } else {
            0
        };
        let mut core = Self {
            role: UtpRole::Responder,
            recv_id: syn.conn_id.wrapping_add(1),
            send_id: syn.conn_id,
            phase: UtpPhase::Connected,
            seq_nr: start_seq,
            acked_seq_nr: start_seq.wrapping_sub(1),
            ack_nr: syn.seq_nr,
            outbuf: VecDeque::new(),
            write_buf: VecDeque::new(),
            write_eof: false,
            fin_seq: None,
            fin_acked: false,
            reorder: BTreeMap::new(),
            in_eof_seq: None,
            delivered_eof: false,
            cwnd: i64::from(MTU as u32) * (1 << 16),
            ssthres: 0,
            slow_start: true,
            adv_wnd: syn.wnd_size,
            in_flight: 0,
            rto_ms: MIN_RTO_MS,
            num_timeouts: 0,
            dup_acks: 0,
            confirmed: true,
            reply_micro: reply,
            delay_hist: TimestampHistory::default(),
            their_delay_hist: TimestampHistory::default(),
            delay_sample_ring: [u32::MAX; DELAY_RING_LEN],
            delay_sample_idx: 0,
            last_history_step_ms: now_ms,
            send_delay: 0,
            recv_delay: 0,
            last_recv_ms: now_ms,
            last_send_ms: now_ms,
            now_ms,
            mtu_floor: MTU_FLOOR_INIT,
            mtu_ceiling: MTU_CEILING_INIT,
            mtu: MTU,
            mtu_seq: 0,
            fast_resend_seq: start_seq,
            rtt_avg: SlidingAverage::default(),
            nagle: true,
            nagle_packet: None,
            nagle_seq_nr: 0,
        };
        if syn.ts_micros != 0 {
            core.their_delay_hist.add_sample(reply, false);
        }
        let ack = UtpHeader {
            ptype: ST_STATE,
            conn_id: core.send_id,
            ts_micros,
            ts_diff_micros: core.reply_micro,
            wnd_size: RECV_BUFFER_CAP as u32,
            seq_nr: start_seq,
            ack_nr: syn.seq_nr,
        };
        (core, vec![encode_packet(&ack, &[])])
    }

    fn my_header(&self, ptype: u8, seq: u16, now_ms: u64) -> UtpHeader {
        UtpHeader {
            ptype,
            conn_id: self.send_id,
            ts_micros: now_micros(now_ms),
            ts_diff_micros: self.reply_micro,
            wnd_size: self.recv_window() as u32,
            seq_nr: seq,
            ack_nr: self.ack_nr,
        }
    }

    fn recv_window(&self) -> usize {
        let buffered: usize = self.reorder.values().map(|v| v.len()).sum();
        RECV_BUFFER_CAP.saturating_sub(buffered)
    }

    #[must_use]
    pub fn window_left(&self) -> usize {
        let cwnd = (self.cwnd >> 16) as usize;
        cwnd.min(self.adv_wnd as usize)
            .saturating_sub(self.in_flight)
    }

    #[must_use]
    pub fn write_pending(&self) -> usize {
        self.write_buf.len() + self.nagle_packet.as_ref().map_or(0, |p| p.payload.len())
    }

    #[must_use]
    pub fn in_flight_bytes(&self) -> usize {
        self.in_flight
    }

    #[must_use]
    pub fn send_delay(&self) -> i32 {
        self.send_delay
    }

    #[must_use]
    pub fn recv_delay(&self) -> i32 {
        self.recv_delay
    }

    pub fn write(&mut self, bytes: &[u8]) -> usize {
        if self.write_eof || self.phase == UtpPhase::Closed || self.phase == UtpPhase::FinSent {
            return 0;
        }
        self.write_buf.extend(bytes.iter().copied());
        bytes.len()
    }

    pub fn finish(&mut self) {
        self.write_eof = true;
    }

    pub fn flush(&mut self, effects: &mut CoreEffects) {
        if self.phase == UtpPhase::Closed || self.phase == UtpPhase::SynSent {
            return;
        }
        while self.try_send_one_data_packet(effects) {}
        if self.write_eof
            && self.write_buf.is_empty()
            && self.nagle_packet.is_none()
            && self.fin_seq.is_none()
        {
            let seq = self.seq_nr;
            self.fin_seq = Some(seq);
            let h = self.my_header(ST_FIN, seq, self.now_ms);
            let sack_bits = self.build_sack_bits();
            self.outbuf.push_back(OutPacket {
                seq,
                is_fin: true,
                is_probe: false,
                payload: Vec::new(),
                sent_at: self.now_ms,
            });
            self.in_flight += HEADER_LEN;
            self.seq_nr = seq.wrapping_add(1);
            if sack_bits.is_empty() {
                effects.datagrams.push(encode_packet(&h, &[]));
            } else {
                effects
                    .datagrams
                    .push(encode_packet_sack(&h, &[], &sack_bits));
            }
            self.last_send_ms = self.now_ms;
            self.phase = UtpPhase::FinSent;
        }
    }

    fn try_send_one_data_packet(&mut self, effects: &mut CoreEffects) -> bool {
        let out_eof = self.write_eof;
        let force = out_eof;
        let probe = self.mtu_seq == 0
            && self.seq_nr != 0
            && (self.cwnd >> 16) > i64::try_from(self.mtu_floor * 3).unwrap_or(i64::MAX);
        let eff = if probe { self.mtu } else { self.mtu_floor };
        let nagle_size = self.nagle_packet.as_ref().map_or(0, |p| p.payload.len());
        let payload_size = (self.write_buf.len() + nagle_size).min(eff.saturating_sub(HEADER_LEN));
        if payload_size > self.window_left() && !force {
            return false;
        }
        if payload_size == 0 && self.nagle_packet.is_none() {
            return false;
        }
        let fresh = self.nagle_packet.is_none();
        let seq;
        let mut payload;
        let allocated;
        if fresh {
            seq = self.seq_nr;
            payload = self.write_buf.drain(..payload_size).collect();
            allocated = eff;
        } else {
            let held = self.nagle_packet.take().expect("nagle checked");
            seq = held.seq;
            allocated = held.allocated;
            payload = held.payload;
            let size = HEADER_LEN + payload.len();
            let size_left = allocated
                .saturating_sub(size)
                .min(self.write_buf.len())
                .min(eff.saturating_sub(size));
            payload.extend(self.write_buf.drain(..size_left));
        }
        let total = HEADER_LEN + payload.len();
        let undersized = total < allocated.min(eff);
        let hold = self.in_flight > 0
            && undersized
            && !force
            && self.nagle
            && seq_lt(self.acked_seq_nr, self.nagle_seq_nr);
        if hold {
            self.nagle_packet = Some(NaglePacket {
                seq,
                payload,
                allocated,
            });
            return false;
        }
        let is_probe = fresh && probe && total >= self.mtu_floor;
        let h = self.my_header(ST_DATA, seq, self.now_ms);
        let sack_bits = self.build_sack_bits();
        self.outbuf.push_back(OutPacket {
            seq,
            is_fin: false,
            is_probe,
            payload: payload.clone(),
            sent_at: self.now_ms,
        });
        if is_probe {
            self.mtu_seq = seq;
        }
        self.in_flight += total;
        self.seq_nr = seq.wrapping_add(1);
        if undersized {
            self.nagle_seq_nr = seq;
        }
        if sack_bits.is_empty() {
            effects.datagrams.push(encode_packet(&h, &payload));
        } else {
            effects
                .datagrams
                .push(encode_packet_sack(&h, &payload, &sack_bits));
        }
        self.last_send_ms = self.now_ms;
        true
    }

    pub fn on_packet(&mut self, h: &UtpHeader, payload: &[u8], now_ms: u64) -> CoreEffects {
        self.on_packet_ext(h, payload, None, now_ms)
    }

    pub fn on_packet_ext(
        &mut self,
        h: &UtpHeader,
        payload: &[u8],
        sack: Option<&[u8]>,
        now_ms: u64,
    ) -> CoreEffects {
        self.now_ms = now_ms;
        let mut effects = CoreEffects::default();
        if self.phase == UtpPhase::Closed {
            return effects;
        }
        if h.ptype == ST_RESET {
            self.phase = UtpPhase::Closed;
            effects.error = Some(UtpError::Reset);
            return effects;
        }
        if h.ptype == ST_SYN {
            if self.role == UtpRole::Responder {
                let mut ack = self.my_header(ST_STATE, self.seq_nr, now_ms);
                ack.ack_nr = h.seq_nr;
                effects.datagrams.push(encode_packet(&ack, &[]));
                self.last_send_ms = now_ms;
            }
            return effects;
        }
        self.last_recv_ms = now_ms;
        let step = now_ms.saturating_sub(self.last_history_step_ms) > HISTORY_STEP_MS;
        if step {
            self.last_history_step_ms = now_ms;
        }
        let mut their_delay = 0u32;
        if h.ts_micros != 0 {
            self.reply_micro = now_micros(now_ms).wrapping_sub(h.ts_micros);
            let prev_base = if self.their_delay_hist.initialized() {
                self.their_delay_hist.base()
            } else {
                0
            };
            their_delay = self.their_delay_hist.add_sample(self.reply_micro, step);
            let base_change = self.their_delay_hist.base().wrapping_sub(prev_base) as i32;
            if prev_base != 0
                && base_change < 0
                && base_change > -DRIFT_COMPENSATION_LIMIT
                && self.delay_hist.initialized()
            {
                self.delay_hist.adjust_base(-base_change);
            }
        }
        let sample = if h.ts_diff_micros == i32::MAX as u32 {
            0
        } else {
            h.ts_diff_micros
        };
        if sample != 0 {
            let delay = self.delay_hist.add_sample(sample, step);
            self.delay_sample_ring[self.delay_sample_idx] = delay;
            self.delay_sample_idx = (self.delay_sample_idx + 1) % DELAY_RING_LEN;
        }
        if h.ptype == ST_STATE && self.phase == UtpPhase::SynSent {
            self.ack_nr = h.seq_nr.wrapping_sub(1);
            self.phase = UtpPhase::Connected;
            effects.established = true;
            self.rto_ms = MIN_RTO_MS;
            self.num_timeouts = 0;
            self.confirmed = true;
        }
        let digest = self.process_ack(h, sack, &mut effects);
        if let Some(min_rtt_ms) = digest {
            let min_rtt_us = u64::from(min_rtt_ms).saturating_mul(1000);
            self.recv_delay = i32::try_from(
                u64::from(their_delay)
                    .min(min_rtt_us)
                    .min(u64::try_from(i64::from(i32::MAX)).unwrap_or(u64::MAX)),
            )
            .unwrap_or(i32::MAX);
        }
        if h.ptype == ST_DATA || h.ptype == ST_FIN {
            self.process_payload(h, payload, &mut effects);
        }
        self.num_timeouts = 0;
        effects
    }

    fn rtt_base_ms(&self) -> u64 {
        let est = i64::from(self.rtt_avg.mean()) + 2 * i64::from(self.rtt_avg.avg_deviation());
        if self.rtt_avg.num_samples() > 0 && est > 0 {
            u64::try_from(est).unwrap_or(MIN_RTO_MS).max(MIN_RTO_MS)
        } else {
            MIN_RTO_MS
        }
    }

    #[must_use]
    pub fn current_timeout_ms(&self) -> u64 {
        if self.phase == UtpPhase::SynSent {
            return CONNECT_TIMEOUT_MS;
        }
        if self.num_timeouts >= TIMEOUT_BACKOFF_CAP_NUM {
            return MAX_TIMEOUT_MS;
        }
        let mut timeout = self.rto_ms.max(MIN_RTO_MS);
        if self.num_timeouts > 0 {
            timeout += (1u64 << (self.num_timeouts - 1)) * 1000;
        }
        timeout.min(MAX_TIMEOUT_MS)
    }

    fn update_mtu_limits(&mut self) {
        if self.mtu_floor > self.mtu_ceiling {
            self.mtu_ceiling = self.mtu_floor;
            self.mtu_floor = (MTU_FLOOR_INIT + self.mtu_ceiling) / 2;
        }
        self.mtu = (self.mtu_floor + self.mtu_ceiling) / 2;
        if (self.cwnd >> 16) < i64::try_from(self.mtu).unwrap_or(i64::MAX) {
            self.cwnd = i64::try_from(self.mtu).unwrap_or(i64::MAX) * (1 << 16);
        }
        self.mtu_seq = 0;
    }

    #[must_use]
    fn build_sack_bits(&self) -> Vec<u8> {
        if self.reorder.is_empty() {
            return Vec::new();
        }
        let first = *self.reorder.keys().next().expect("non-empty checked");
        let last = *self.reorder.keys().next_back().expect("non-empty checked");
        let span = usize::from(seq_diff(last, first));
        let max_bytes = self.mtu_floor.saturating_sub(HEADER_LEN + 2).max(1);
        let bytes = span.div_ceil(8).clamp(1, max_bytes);
        let mut bits = vec![0u8; bytes];
        let mut ack = self.ack_nr.wrapping_add(2);
        for byte in &mut bits {
            for i in 0..8 {
                if self.reorder.contains_key(&ack) {
                    *byte |= 1 << i;
                }
                ack = ack.wrapping_add(1);
            }
        }
        bits
    }

    fn maybe_inc_acked_seq(&mut self) {
        while let Some(front) = self.outbuf.front() {
            if front.seq == self.acked_seq_nr.wrapping_add(1) {
                self.acked_seq_nr = front.seq;
            } else {
                break;
            }
        }
    }

    fn ack_one(&mut self, pkt: OutPacket) -> (usize, u32) {
        let size = HEADER_LEN + pkt.payload.len();
        self.in_flight = self.in_flight.saturating_sub(size);
        let rtt = self.now_ms.saturating_sub(pkt.sent_at).max(1);
        let rtt = u32::try_from(rtt.min(u64::from(u32::MAX))).unwrap_or(u32::MAX);
        self.rtt_avg
            .add_sample(i32::try_from(u64::from(rtt).min(i32::MAX as u64)).unwrap_or(i32::MAX));
        self.rto_ms = self.rtt_base_ms();
        let probe_size = HEADER_LEN + pkt.payload.len();
        if pkt.is_probe && self.mtu_seq != 0 && pkt.seq == self.mtu_seq {
            self.mtu_floor = self.mtu_floor.max(probe_size);
            self.update_mtu_limits();
        }
        if self.fast_resend_seq == pkt.seq {
            self.fast_resend_seq = self.fast_resend_seq.wrapping_add(1);
        }
        (size, rtt)
    }

    fn resend_pkt(&mut self, seq: u16, effects: &mut CoreEffects) -> bool {
        let Some(idx) = self.outbuf.iter().position(|p| p.seq == seq) else {
            return false;
        };
        let pkt = &self.outbuf[idx];
        if self.mtu_seq != 0
            && seq == self.mtu_seq
            && self.acked_seq_nr.wrapping_add(1) == self.mtu_seq
        {
            self.mtu_ceiling = (HEADER_LEN + pkt.payload.len()).saturating_sub(1);
            self.update_mtu_limits();
        }
        let pkt = &self.outbuf[idx];
        let ptype = if pkt.is_fin { ST_FIN } else { ST_DATA };
        let h = self.my_header(ptype, pkt.seq, self.now_ms);
        let sack_bits = self.build_sack_bits();
        if sack_bits.is_empty() {
            effects.datagrams.push(encode_packet(&h, &pkt.payload));
        } else {
            effects
                .datagrams
                .push(encode_packet_sack(&h, &pkt.payload, &sack_bits));
        }
        self.last_send_ms = self.now_ms;
        true
    }

    fn process_ack(
        &mut self,
        h: &UtpHeader,
        sack: Option<&[u8]>,
        effects: &mut CoreEffects,
    ) -> Option<u32> {
        let cmp_seq = self.seq_nr.wrapping_sub(1);
        if seq_lt(cmp_seq, h.ack_nr)
            || seq_lt(
                h.ack_nr,
                self.acked_seq_nr.wrapping_sub(DUP_ACK_LIMIT as u16),
            )
        {
            self.adv_wnd = h.wnd_size;
            if let Some(bits) = sack {
                let mut dropped = u32::MAX;
                self.process_sack(h.ack_nr, bits, effects, &mut dropped);
            }
            return None;
        }
        let prev_in_flight = self.in_flight;
        let mut min_rtt_ms = u32::MAX;
        let mut acked_bytes = 0usize;
        while let Some(front) = self.outbuf.front() {
            if seq_diff(h.ack_nr, front.seq) >= ACK_MASK / 2 {
                break;
            }
            let pkt = self.outbuf.pop_front().expect("front checked");
            let (size, rtt) = self.ack_one(pkt);
            min_rtt_ms = min_rtt_ms.min(rtt);
            acked_bytes += size;
        }
        if seq_diff(h.ack_nr, self.acked_seq_nr) < ACK_MASK / 2 {
            self.acked_seq_nr = h.ack_nr;
        }
        if let Some(bits) = sack {
            acked_bytes += self.process_sack(h.ack_nr, bits, effects, &mut min_rtt_ms);
        }
        if acked_bytes > 0 {
            self.num_timeouts = 0;
            self.confirmed = true;
            self.dup_acks = 0;
            self.maybe_inc_acked_seq();
            let mut new_cwnd = self.cwnd;
            let mut exit_slow_start = false;
            let mut new_ssthres = self.ssthres;
            let sample_seen = h.ts_diff_micros != 0 && h.ts_diff_micros != i32::MAX as u32;
            if sample_seen && prev_in_flight > 0 {
                let mut delay = self.delay_sample_ring.iter().copied().min().unwrap_or(0);
                let min_rtt_us = u64::from(min_rtt_ms).saturating_mul(1000);
                let min_rtt_us = u32::try_from(min_rtt_us).unwrap_or(u32::MAX);
                if delay > min_rtt_us {
                    delay = min_rtt_us;
                }
                let out = ledbat_adjust(
                    i32::try_from(acked_bytes).unwrap_or(i32::MAX),
                    i64::from(delay),
                    i32::try_from(prev_in_flight).unwrap_or(i32::MAX),
                    self.cwnd,
                    self.slow_start,
                    self.ssthres,
                    self.mtu,
                );
                new_cwnd = out.new_cwnd;
                exit_slow_start = out.exit_slow_start;
                new_ssthres = out.new_ssthres;
                self.send_delay =
                    i32::try_from(u64::from(delay).min(i32::MAX as u64)).unwrap_or(i32::MAX);
            }
            self.cwnd = new_cwnd;
            if exit_slow_start {
                self.slow_start = false;
            }
            self.ssthres = new_ssthres;
            if self
                .fin_seq
                .is_some_and(|f| f == h.ack_nr || seq_lt(f, h.ack_nr))
            {
                self.fin_acked = true;
                effects.fin_acked = true;
            }
            if self.fin_acked && self.delivered_eof {
                self.phase = UtpPhase::Closed;
            }
            let eff_now = if self.mtu_seq == 0 {
                self.mtu_floor
            } else {
                self.mtu
            };
            let nagle_ready =
                self.nagle_packet.is_some() && !seq_lt(self.acked_seq_nr, self.nagle_seq_nr);
            if (self.window_left() >= eff_now && !self.write_buf.is_empty()) || nagle_ready {
                effects.window_opened = true;
            }
        } else if seq_diff(h.ack_nr, self.acked_seq_nr) == 0 && !self.outbuf.is_empty() {
            self.dup_acks += 1;
            if self.dup_acks >= DUP_ACK_LIMIT
                && self.fast_resend_seq == self.acked_seq_nr.wrapping_add(1)
            {
                self.dup_acks = 0;
                let target = self.acked_seq_nr.wrapping_add(1);
                if self.resend_pkt(target, effects) {
                    self.fast_resend_seq = target.wrapping_add(1);
                }
            }
        }
        self.adv_wnd = h.wnd_size;
        Some(min_rtt_ms)
    }

    fn process_sack(
        &mut self,
        peer_ack: u16,
        bits: &[u8],
        effects: &mut CoreEffects,
        min_rtt_ms: &mut u32,
    ) -> usize {
        if bits.is_empty() {
            return 0;
        }
        let mut acked_bytes = 0usize;
        let mut candidates: Vec<u16> = Vec::new();
        if !seq_lt(peer_ack.wrapping_add(1), self.fast_resend_seq) {
            candidates.push(peer_ack.wrapping_add(1));
        }
        let mut ack = peer_ack.wrapping_add(2);
        'bits: for byte in bits {
            for i in 0..8 {
                if ack == self.seq_nr {
                    break 'bits;
                }
                if byte & (1 << i) != 0 {
                    if let Some(pos) = self.outbuf.iter().position(|p| p.seq == ack) {
                        let pkt = self.outbuf.remove(pos).expect("position checked");
                        let (size, rtt) = self.ack_one(pkt);
                        *min_rtt_ms = (*min_rtt_ms).min(rtt);
                        acked_bytes += size;
                    } else {
                        self.maybe_inc_acked_seq();
                    }
                } else if !seq_lt(ack, self.fast_resend_seq)
                    && candidates.len() < FAST_RESEND_CANDIDATES
                {
                    candidates.push(ack);
                }
                ack = ack.wrapping_add(1);
            }
        }
        if self.outbuf.is_empty() {
            self.dup_acks = 0;
        }
        let mut dups = 0u32;
        let mut last_resend = peer_ack
            .wrapping_add(2)
            .wrapping_add((bits.len() as u16) * 8);
        'rev: for byte in bits.iter().rev() {
            for i in (0..8).rev() {
                if byte & (1 << i) != 0 {
                    dups += 1;
                }
                if dups > DUP_ACK_LIMIT {
                    break 'rev;
                }
                last_resend = last_resend.wrapping_sub(1);
            }
        }
        if dups <= DUP_ACK_LIMIT {
            candidates.clear();
        }
        while let Some(&tail) = candidates.last() {
            if seq_lt(tail, last_resend) {
                break;
            }
            candidates.pop();
        }
        let mut cut_cwnd = true;
        for seq in candidates {
            if cut_cwnd && (seq != self.mtu_seq || self.mtu_seq == 0) {
                self.cwnd_shrink_on_loss();
                cut_cwnd = false;
            }
            if self.resend_pkt(seq, effects) {
                self.dup_acks = 0;
                self.fast_resend_seq = seq.wrapping_add(1);
            }
        }
        acked_bytes
    }

    fn cwnd_shrink_on_loss(&mut self) {
        let loss_floor = i64::try_from(self.mtu).unwrap_or(i64::MAX) * (1 << 16);
        self.cwnd = (self.cwnd * LOSS_MULTIPLIER / 100).max(loss_floor);
        self.ssthres = i32::try_from(self.cwnd >> 16).unwrap_or(i32::MAX);
        self.slow_start = false;
    }

    fn process_payload(&mut self, h: &UtpHeader, payload: &[u8], effects: &mut CoreEffects) {
        if self.in_eof_seq.is_some_and(|e| seq_lt(e, h.seq_nr)) {
            return;
        }
        if h.ptype == ST_FIN {
            self.in_eof_seq = Some(h.seq_nr);
        }
        let in_order = seq_diff(h.seq_nr, self.ack_nr) == 1;
        if in_order {
            let mut ack_target = h.seq_nr;
            if !payload.is_empty() {
                effects.data.push(payload.to_vec());
            }
            loop {
                let next = self.reorder.keys().next().copied();
                match next {
                    Some(k) if seq_diff(k, ack_target) == 1 => {
                        let pkt = self.reorder.remove(&k).expect("key exists");
                        if !pkt.is_empty() {
                            effects.data.push(pkt);
                        }
                        ack_target = k;
                    }
                    _ => break,
                }
            }
            self.ack_nr = ack_target;
        } else if seq_lt(self.ack_nr, h.seq_nr) && self.reorder.len() < MAX_REORDER {
            self.reorder
                .entry(h.seq_nr)
                .or_insert_with(|| payload.to_vec());
        }
        let ack = self.my_header(ST_STATE, self.seq_nr, self.now_ms);
        let sack_bits = self.build_sack_bits();
        if sack_bits.is_empty() {
            effects.datagrams.push(encode_packet(&ack, &[]));
        } else {
            effects
                .datagrams
                .push(encode_packet_sack(&ack, &[], &sack_bits));
        }
        self.last_send_ms = self.now_ms;
        if self.in_eof_seq.is_some_and(|e| e == self.ack_nr) {
            self.delivered_eof = true;
            effects.eof = true;
            if self.fin_acked {
                self.phase = UtpPhase::Closed;
            }
        }
    }

    pub fn tick(&mut self, now_ms: u64) -> CoreEffects {
        self.now_ms = now_ms;
        let mut effects = CoreEffects::default();
        if self.phase == UtpPhase::Closed {
            return effects;
        }
        if now_ms.saturating_sub(self.last_recv_ms) >= IDLE_CLOSE_MS {
            self.phase = UtpPhase::Closed;
            effects.error = Some(UtpError::Timeout);
            return effects;
        }
        if now_ms.saturating_sub(self.last_recv_ms) >= KEEPALIVE_MS
            && now_ms.saturating_sub(self.last_send_ms) >= KEEPALIVE_MS
        {
            let h = self.my_header(ST_STATE, self.seq_nr, now_ms);
            effects.datagrams.push(encode_packet(&h, &[]));
            self.last_send_ms = now_ms;
        }
        if self.outbuf.is_empty() {
            return effects;
        }
        let timeout_at = self
            .outbuf
            .front()
            .map(|p| p.sent_at.saturating_add(self.current_timeout_ms()))
            .unwrap_or(u64::MAX);
        if now_ms < timeout_at {
            return effects;
        }
        let mut ignore_loss = false;
        if self.mtu_seq != 0
            && self.acked_seq_nr.wrapping_add(1) == self.mtu_seq
            && self.seq_nr.wrapping_sub(1) == self.mtu_seq
        {
            self.mtu_ceiling = self.mtu.saturating_sub(1);
            self.update_mtu_limits();
            ignore_loss = true;
        }
        if !ignore_loss {
            self.num_timeouts += 1;
        }
        let max_resends = match self.phase {
            UtpPhase::SynSent => SYN_RESENDS,
            UtpPhase::FinSent => FIN_RESENDS,
            _ => NUM_RESENDS,
        };
        if (self.phase == UtpPhase::SynSent && !self.confirmed && self.num_timeouts > SYN_RESENDS)
            || self.num_timeouts > max_resends
        {
            self.phase = UtpPhase::Closed;
            effects.error = Some(UtpError::Timeout);
            return effects;
        }
        if !ignore_loss && (self.phase == UtpPhase::Connected || self.phase == UtpPhase::FinSent) {
            if self.in_flight == 0 && (self.cwnd >> 16) >= i64::try_from(self.mtu).unwrap_or(0) {
                self.cwnd = (self.cwnd * 2 / 3)
                    .max(i64::try_from(self.mtu).unwrap_or(i64::MAX) * (1 << 16));
            } else {
                self.cwnd = i64::try_from(self.mtu).unwrap_or(i64::MAX) * (1 << 16);
            }
            self.slow_start = true;
        }
        self.mtu_seq = 0;
        let resend_window = seq_diff(self.seq_nr, self.acked_seq_nr).max(1);
        let resends: Vec<(u16, bool, Vec<u8>)> = self
            .outbuf
            .iter()
            .filter(|p| seq_diff(p.seq, self.acked_seq_nr) <= resend_window)
            .map(|p| (p.seq, p.is_fin, p.payload.clone()))
            .collect();
        for (seq, is_fin, payload) in resends {
            let ptype = if is_fin { ST_FIN } else { ST_DATA };
            let h = self.my_header(ptype, seq, now_ms);
            let sack_bits = self.build_sack_bits();
            if sack_bits.is_empty() {
                effects.datagrams.push(encode_packet(&h, &payload));
            } else {
                effects
                    .datagrams
                    .push(encode_packet_sack(&h, &payload, &sack_bits));
            }
        }
        for pkt in self.outbuf.iter_mut() {
            if seq_diff(pkt.seq, self.acked_seq_nr) <= resend_window {
                pkt.sent_at = now_ms;
                pkt.is_probe = false;
            }
        }
        self.last_send_ms = now_ms;
        effects
    }

    #[must_use]
    pub fn readable_eof(&self) -> bool {
        self.delivered_eof
    }

    #[must_use]
    pub fn fin_acked(&self) -> bool {
        self.fin_acked
    }
}

fn now_micros(now_ms: u64) -> u32 {
    (now_ms.wrapping_mul(1000) & 0xFFFF_FFFF) as u32
}

fn start_seq_from(syn: &UtpHeader) -> u16 {
    let x = syn
        .conn_id
        .rotate_left(8)
        .wrapping_mul(31)
        .wrapping_add(syn.seq_nr)
        ^ syn.ack_nr.rotate_left(3);
    if x == 0 {
        0xFFFF
    } else {
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wire(effects: &CoreEffects) -> Vec<(UtpHeader, Vec<u8>)> {
        effects
            .datagrams
            .iter()
            .map(|d| decode_packet(d).expect("decode wire"))
            .map(|(h, p)| (h, p.to_vec()))
            .collect()
    }

    fn handshake(seed: u16) -> (UtpCore, UtpCore) {
        let (mut a, mut a_init) = UtpCore::connect(0, seed, 1_000);
        let syn_wire = a_init.remove(0);
        let (syn_h, _) = decode_packet(&syn_wire).expect("decode syn");
        let (b, mut b_init) = UtpCore::accept(&syn_h, 5, 2_000);
        let synack_wire = b_init.remove(0);
        let (synack_h, _) = decode_packet(&synack_wire).expect("decode synack");
        let eff = a.on_packet(&synack_h, &[], 10);
        assert!(eff.established);
        assert_eq!(a.ack_nr, synack_h.seq_nr.wrapping_sub(1));
        assert!(
            a.outbuf.is_empty(),
            "SYN-ACK 必须 ack 掉 SYN（否则 SYN 永久重传）"
        );
        assert_eq!(a.phase, UtpPhase::Connected);
        assert_eq!(b.phase, UtpPhase::Connected);
        assert_eq!(a.send_id, seed.wrapping_add(1));
        assert_eq!(a.recv_id, seed);
        assert_eq!(b.send_id, seed);
        assert_eq!(b.recv_id, seed.wrapping_add(1));
        (a, b)
    }

    #[test]
    fn codec_round_trip() {
        let h = UtpHeader {
            ptype: ST_DATA,
            conn_id: 0xBEEF,
            ts_micros: 123_456_789,
            ts_diff_micros: 42,
            wnd_size: 65_535 * 16,
            seq_nr: 0x1234,
            ack_nr: 0x4321,
        };
        let wire = encode_packet(&h, b"hello");
        let (h2, payload) = decode_packet(&wire).expect("decode");
        assert_eq!(h2, h);
        assert_eq!(payload, b"hello");
    }

    #[test]
    fn codec_rejects_short_and_bad_version_and_type() {
        assert!(decode_packet(&[0u8; 19]).is_none());
        let mut wire = vec![0u8; 20];
        wire[0] = (ST_DATA << 4) | 2;
        assert!(decode_packet(&wire).is_none());
        wire[0] = (9 << 4) | 1;
        assert!(decode_packet(&wire).is_none());
    }

    #[test]
    fn codec_skips_extension_chain() {
        let mut wire = vec![0u8; 20];
        wire[0] = (ST_DATA << 4) | 1;
        wire[1] = 4;
        wire.extend_from_slice(&[0, 2, 0xAA, 0xBB]);
        wire.extend_from_slice(b"payload");
        let (h, payload) = decode_packet(&wire).expect("decode with extensions");
        assert_eq!(h.ptype, ST_DATA);
        assert_eq!(payload, b"payload");
        assert!(decode_packet(&[0u8, 4, 0, 2]).is_none(), "截断扩展链拒绝");
    }

    #[test]
    fn seq_algebra_matches_lt_compare_less_wrap() {
        assert!(seq_lt(5, 10));
        assert!(seq_lt(0xFFFF, 0));
        assert!(!seq_lt(10, 5));
        assert!(!seq_lt(7, 7));
        assert!(!seq_lt(0x7FFF, 0));
        assert_eq!(seq_diff(10, 5), 5);
        assert_eq!(seq_diff(5, 10), 0xFFFB);
    }

    #[test]
    fn ledbat_grows_when_below_target() {
        let base = 4040i64 * (1 << 16);
        let out = ledbat_adjust(1010, 0, 4040, base, false, 0, MTU);
        assert!(out.new_cwnd > base);
        assert!(!out.exit_slow_start);
    }

    #[test]
    fn ledbat_freezes_when_above_target() {
        let base = 4040i64 * (1 << 16);
        let out = ledbat_adjust(1010, 200 * 1000, 4040, base, false, 0, MTU);
        assert_eq!(out.new_cwnd, base);
    }

    #[test]
    fn ledbat_floor_is_one_mtu() {
        let out = ledbat_adjust(
            1010,
            TARGET_DELAY_MS * 1000,
            1010,
            MTU as i64 * (1 << 16),
            false,
            0,
            MTU,
        );
        assert_eq!(out.new_cwnd, i64::from(MTU as u32) * (1 << 16));
    }

    #[test]
    fn ledbat_slow_start_exponential_then_exit() {
        let out = ledbat_adjust(1010, 0, 1010, MTU as i64 * (1 << 16), true, 4, MTU);
        assert!(out.new_cwnd > MTU as i64 * (1 << 16));
        assert!(out.exit_slow_start);
    }

    #[test]
    fn timestamp_history_initializes_and_tracks_base_minimum() {
        let mut w = TimestampHistory::default();
        assert!(!w.initialized());
        assert_eq!(w.add_sample(50_000, false), 0);
        assert!(w.initialized());
        assert_eq!(w.base(), 50_000);
        assert_eq!(w.add_sample(60_000, false), 10_000);
        assert_eq!(w.add_sample(55_000, false), 5_000);
        assert_eq!(w.base(), 50_000);
        assert_eq!(w.add_sample(40_000, false), 0);
        assert_eq!(w.base(), 40_000);
    }

    #[test]
    fn timestamp_history_step_requires_120_samples() {
        let mut w = TimestampHistory::default();
        assert_eq!(w.add_sample(90_000, false), 0);
        for _ in 0..118 {
            w.add_sample(91_000, false);
        }
        w.add_sample(92_000, true);
        assert_eq!(w.base(), 90_000, "不足门槛分钟步进不推进桶");
        for _ in 0..119 {
            w.add_sample(93_000, false);
        }
        assert_eq!(w.add_sample(94_000, true), 4_000);
        assert_eq!(
            w.base(),
            90_000,
            "步进写新桶，初始化填充的旧桶仍压住基线（20 分钟窗口语义）"
        );
        assert_eq!(w.add_sample(89_000, false), 0);
        assert_eq!(w.base(), 89_000, "更低样本立即压低基线");
    }

    #[test]
    fn timestamp_history_base_is_min_of_20_minute_buckets() {
        let mut w = TimestampHistory::default();
        assert_eq!(w.add_sample(100_000, false), 0);
        let mut base = 100_000u32;
        for minute in 1..=19u32 {
            let sample = 100_000 + minute * 1_000;
            for _ in 0..121 {
                w.add_sample(sample, false);
            }
            base = base.min(sample);
            assert_eq!(w.add_sample(sample, true), sample - base);
            assert_eq!(w.base(), base);
        }
        let floor = 50_000;
        for _ in 0..121 {
            w.add_sample(101_000, false);
        }
        assert_eq!(w.add_sample(floor, true), 0);
        assert_eq!(w.base(), floor);
        for _ in 0..121 {
            w.add_sample(150_000, false);
        }
        assert_eq!(w.add_sample(150_000, true), 100_000);
        assert_eq!(w.base(), floor, "20 桶历史保留旧低点");
    }

    #[test]
    fn timestamp_history_adjust_base_clamps_history() {
        let mut w = TimestampHistory::default();
        assert_eq!(w.add_sample(60_000, false), 0);
        assert_eq!(w.add_sample(70_000, false), 10_000);
        w.adjust_base(5_000);
        assert_eq!(w.base(), 65_000);
        assert_eq!(w.add_sample(70_000, false), 5_000);
        assert_eq!(w.add_sample(64_000, false), 0);
        assert_eq!(w.base(), 64_000);
    }

    #[test]
    fn wrap_compare_u32_matches_lt_compare_less_wrap() {
        assert!(cmp_lt_wrap_u32(5, 10));
        assert!(cmp_lt_wrap_u32(0xFFFF_FFFF, 0));
        assert!(!cmp_lt_wrap_u32(10, 5));
        assert!(!cmp_lt_wrap_u32(7, 7));
        assert!(!cmp_lt_wrap_u32(0x7FFF_FFFF, 0));
    }

    #[test]
    fn handshake_establishes_both_sides() {
        let _ = handshake(777);
    }

    #[test]
    fn duplicate_syn_reacked_idempotent() {
        let (mut a, mut b) = handshake(778);
        let syn = UtpHeader {
            ptype: ST_SYN,
            conn_id: 778,
            ts_micros: 1_000,
            ts_diff_micros: 0,
            wnd_size: 0,
            seq_nr: 1,
            ack_nr: 0,
        };
        let _ = &mut a;
        let eff = b.on_packet(&syn, &[], 50);
        assert_eq!(eff.datagrams.len(), 1);
        let w = wire(&eff);
        assert_eq!(w[0].0.ptype, ST_STATE);
        assert_eq!(w[0].0.ack_nr, 1);
    }

    #[test]
    fn data_transfer_ordered_delivery_and_ack() {
        let (mut a, mut b) = handshake(1004);
        a.write(b"hello world");
        let mut effects = CoreEffects::default();
        a.flush(&mut effects);
        let w = wire(&effects);
        assert_eq!(w.len(), 1);
        assert_eq!(w[0].0.ptype, ST_DATA);
        assert_eq!(w[0].1, b"hello world");
        let eff_b = b.on_packet(&w[0].0, &w[0].1, 20);
        assert_eq!(eff_b.data, vec![b"hello world".to_vec()]);
        let acks = wire(&eff_b);
        assert_eq!(acks.len(), 1);
        assert_eq!(acks[0].0.ptype, ST_STATE);
        assert_eq!(acks[0].0.ack_nr, w[0].0.seq_nr);
        let _eff_a = a.on_packet(&acks[0].0, &[], 30);
        assert_eq!(a.in_flight, 0);
        assert!(a.outbuf.is_empty());
    }

    #[test]
    fn retransmit_recovers_dropped_packet() {
        let (mut a, mut b) = handshake(1008);
        a.write(b"lost-packet");
        let mut effects = CoreEffects::default();
        a.flush(&mut effects);
        let _dropped = wire(&effects).remove(0);
        let tick = a.tick(MIN_RTO_MS + 11);
        assert_eq!(tick.datagrams.len(), 1);
        let w = wire(&tick);
        assert_eq!(w[0].0.ptype, ST_DATA);
        assert_eq!(w[0].1, b"lost-packet");
        let eff_b = b.on_packet(&w[0].0, &w[0].1, MIN_RTO_MS + 2);
        assert_eq!(eff_b.data.len(), 1);
    }

    #[test]
    fn out_of_order_packets_reorder_and_ack_advances() {
        let (mut a, mut b) = handshake(1012);
        let probe_chunk: Vec<u8> = vec![0x41; MTU - HEADER_LEN];
        let chunk: Vec<u8> = vec![0x42; MTU_FLOOR_INIT - HEADER_LEN];
        a.write(&probe_chunk);
        a.write(&chunk);
        a.write(&chunk);
        let mut effects = CoreEffects::default();
        a.flush(&mut effects);
        let w = wire(&effects);
        assert_eq!(w.len(), 3, "探测首包 + 两 floor 包");
        let eff_b = b.on_packet(&w[1].0, &w[1].1, 10);
        assert!(eff_b.data.is_empty());
        let eff_b = b.on_packet(&w[2].0, &w[2].1, 11);
        assert!(eff_b.data.is_empty());
        let eff_b = b.on_packet(&w[0].0, &w[0].1, 12);
        assert_eq!(eff_b.data, vec![probe_chunk, chunk.clone(), chunk.clone()]);
        let acks = wire(&eff_b);
        assert_eq!(acks[0].0.ack_nr, w[2].0.seq_nr);
    }

    #[test]
    fn fin_closes_stream_after_ack() {
        let (mut a, mut b) = handshake(1016);
        a.write(b"last");
        a.finish();
        let mut effects = CoreEffects::default();
        a.flush(&mut effects);
        let w = wire(&effects);
        assert_eq!(w.len(), 2);
        assert_eq!(w[0].0.ptype, ST_DATA);
        assert_eq!(w[1].0.ptype, ST_FIN);
        assert_eq!(a.phase, UtpPhase::FinSent);
        let eff_b1 = b.on_packet(&w[0].0, &w[0].1, 10);
        let eff_b2 = b.on_packet(&w[1].0, &[], 11);
        let acks1 = wire(&eff_b1);
        let acks2 = wire(&eff_b2);
        assert_eq!(acks2[0].0.ack_nr, w[1].0.seq_nr);
        let eff_a1 = a.on_packet(&acks1[0].0, &[], 20);
        assert_eq!(a.phase, UtpPhase::FinSent);
        assert!(!eff_a1.fin_acked, "数据包 ack 不构成 FIN ack");
        let eff_a2 = a.on_packet(&acks2[0].0, &[], 21);
        assert!(eff_a2.fin_acked);
        assert_eq!(a.phase, UtpPhase::FinSent);
        assert!(a.fin_acked());
    }

    #[test]
    fn peer_fin_delivers_eof_and_close_when_both_sides_finish() {
        let (mut a, mut b) = handshake(1020);
        b.write(b"bye");
        b.finish();
        let mut effects = CoreEffects::default();
        b.flush(&mut effects);
        let w = wire(&effects);
        let eff_a1 = a.on_packet(&w[0].0, &w[0].1, 10);
        let eff_a2 = a.on_packet(&w[1].0, &[], 11);
        assert_eq!(eff_a1.data, vec![b"bye".to_vec()]);
        assert!(eff_a2.eof);
        assert!(a.readable_eof());
        assert_eq!(a.phase, UtpPhase::Connected);
        a.finish();
        let mut mine = CoreEffects::default();
        a.flush(&mut mine);
        let my_w = wire(&mine);
        assert_eq!(my_w[0].0.ptype, ST_FIN);
        let eff_b = b.on_packet(&my_w[0].0, &[], 12);
        let acks = wire(&eff_b);
        let eff_a3 = a.on_packet(&acks[0].0, &[], 13);
        assert!(eff_a3.fin_acked);
        assert_eq!(a.phase, UtpPhase::Closed);
    }

    #[test]
    fn reset_terminates_immediately() {
        let (mut a, _b) = handshake(1024);
        let rst = UtpHeader {
            ptype: ST_RESET,
            conn_id: a.recv_id,
            ts_micros: 0,
            ts_diff_micros: 0,
            wnd_size: 0,
            seq_nr: 0,
            ack_nr: a.seq_nr.wrapping_sub(1),
        };
        let eff = a.on_packet(&rst, &[], 10);
        assert_eq!(eff.error, Some(UtpError::Reset));
        assert_eq!(a.phase, UtpPhase::Closed);
    }

    #[test]
    fn syn_timeout_kills_unconfirmed_connection() {
        let (mut a, _init) = UtpCore::connect(0, 555, 1);
        let mut now = 0u64;
        for _ in 0..SYN_RESENDS {
            now += a.current_timeout_ms() + 1;
            let tick = a.tick(now);
            assert_eq!(tick.datagrams.len(), 1, "SYN 重传");
        }
        now += a.current_timeout_ms() + 1;
        let tick = a.tick(now);
        assert_eq!(tick.error, Some(UtpError::Timeout));
        assert_eq!(a.phase, UtpPhase::Closed);
    }

    #[test]
    fn repeated_data_timeouts_reset_cwnd_and_terminate() {
        let (mut a, mut b) = handshake(1028);
        a.write(b"x");
        let mut effects = CoreEffects::default();
        a.flush(&mut effects);
        for d in &effects.datagrams {
            let (h, p) = decode_packet(d).expect("decode data");
            let eff_b = b.on_packet(&h, &p, 11);
            for d2 in &eff_b.datagrams {
                let (h2, p2) = decode_packet(d2).expect("decode ack");
                a.on_packet(&h2, &p2, 12);
            }
        }
        let grown = a.cwnd;
        assert!(
            grown > i64::from(MTU as u32) * (1 << 16),
            "成功 ack 后 cwnd 增长"
        );
        a.write(b"y");
        let mut fx = CoreEffects::default();
        a.flush(&mut fx);
        assert!(!fx.datagrams.is_empty());
        let mut now = 13u64;
        for _ in 0..NUM_RESENDS {
            now += a.current_timeout_ms() + 1;
            let tick = a.tick(now);
            assert!(!tick.datagrams.is_empty());
        }
        assert_eq!(
            a.cwnd,
            i64::from(a.mtu as u32) * (1 << 16),
            "超时重置 1 MSS"
        );
        assert!(a.slow_start);
        now += a.current_timeout_ms() + 1;
        let tick = a.tick(now);
        assert_eq!(tick.error, Some(UtpError::Timeout));
        assert_eq!(a.phase, UtpPhase::Closed);
    }

    #[test]
    fn idle_connection_closes_after_silence() {
        let (mut a, _b) = handshake(1032);
        let tick = a.tick(IDLE_CLOSE_MS + 11);
        assert_eq!(tick.error, Some(UtpError::Timeout));
    }

    #[test]
    fn keepalive_state_sent_when_idle() {
        let (mut a, _b) = handshake(1036);
        let tick = a.tick(KEEPALIVE_MS + 11);
        assert_eq!(tick.datagrams.len(), 1);
        let w = wire(&tick);
        assert_eq!(w[0].0.ptype, ST_STATE);
        assert!(w[0].1.is_empty());
    }

    #[test]
    fn write_respects_congestion_window() {
        let (mut a, _b) = handshake(1040);
        let big = vec![0xABu8; MTU * 64];
        a.write(&big);
        let mut effects = CoreEffects::default();
        a.flush(&mut effects);
        assert!(effects.datagrams.len() < 64);
        let sent: usize = effects.datagrams.iter().map(|d| d.len() - HEADER_LEN).sum();
        assert!(sent <= a.adv_wnd as usize, "发送不得越过对端通告窗口");
        assert_eq!(a.write_pending() + sent, big.len());
    }

    #[test]
    fn full_duplex_transfer_with_random_loss() {
        let (mut a, mut b) = handshake(1044);
        let payload: Vec<u8> = (0..=255u8).cycle().take(96 * 1024).collect();
        a.write(&payload);
        a.finish();
        let mut got = Vec::new();
        let mut inflight: Vec<(UtpHeader, Vec<u8>)> = Vec::new();
        let mut rng = 0x1234_5678u32;
        let mut now = 10u64;
        let mut effects = CoreEffects::default();
        a.flush(&mut effects);
        inflight.extend(wire(&effects));
        let mut pumps = 0usize;
        while pumps < 60_000 && got.len() < payload.len() && a.phase != UtpPhase::Closed {
            pumps += 1;
            now += 5;
            if let Some((h, p)) = inflight.pop() {
                rng = rng.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                if rng % 5 == 0 && h.ptype != ST_STATE {
                    continue;
                }
                let eff = b.on_packet(&h, &p, now);
                got.extend(eff.data.iter().flat_map(|v| v.iter().copied()));
                for d in eff.datagrams {
                    let (h2, p2) = decode_packet(&d).expect("decode");
                    let eff_a = a.on_packet(&h2, p2, now);
                    inflight.extend(wire(&eff_a));
                }
            } else {
                let mut flush_fx = CoreEffects::default();
                a.flush(&mut flush_fx);
                inflight.extend(wire(&flush_fx));
                let tick = a.tick(now);
                inflight.extend(wire(&tick));
            }
        }
        assert_eq!(got.len(), payload.len(), "丢失注入下必须完整送达");
        assert_eq!(got, payload);
    }

    #[test]
    fn sliding_average_tracks_mean_and_deviation() {
        let mut sa = SlidingAverage::default();
        sa.add_sample(100);
        assert_eq!(sa.mean(), 100);
        assert_eq!(sa.avg_deviation(), 0);
        sa.add_sample(200);
        assert_eq!(sa.mean(), 150);
        assert_eq!(sa.avg_deviation(), 100);
        assert_eq!(sa.num_samples(), 2);
        sa.add_sample(150);
        assert_eq!(sa.mean(), 150);
    }

    #[test]
    fn sack_extension_codec_round_trip() {
        let h = UtpHeader {
            ptype: ST_STATE,
            conn_id: 7,
            ts_micros: 9,
            ts_diff_micros: 11,
            wnd_size: 5,
            seq_nr: 3,
            ack_nr: 2,
        };
        let wire = encode_packet_sack(&h, b"px", &[0b0000_0101]);
        let dp = decode_packet_full(&wire).expect("decode full");
        assert_eq!(dp.header, h);
        assert_eq!(dp.sack, Some(&b"\x05"[..]));
        assert_eq!(dp.payload, b"px");
        let mut close_wire = vec![0u8; 20];
        close_wire[0] = (ST_DATA << 4) | 1;
        close_wire[1] = EXT_CLOSE_REASON;
        close_wire.extend_from_slice(&[0, 4, 1, 2, 3, 4]);
        close_wire.extend_from_slice(b"data");
        let dp2 = decode_packet_full(&close_wire).expect("decode close reason");
        assert!(dp2.sack.is_none());
        assert_eq!(dp2.payload, b"data");
        let mut dual_wire = vec![0u8; 20];
        dual_wire[0] = (ST_DATA << 4) | 1;
        dual_wire[1] = 9;
        dual_wire.extend_from_slice(&[EXT_SACK, 1, 0xFF]);
        dual_wire.extend_from_slice(&[0, 2, 0xAA, 0xBB]);
        dual_wire.extend_from_slice(b"z");
        let dp3 = decode_packet_full(&dual_wire).expect("decode dual ext");
        assert_eq!(dp3.sack, Some(&[0xAA, 0xBB][..]));
        assert_eq!(dp3.payload, b"z");
    }

    #[test]
    fn receiver_carries_sack_on_out_of_order() {
        let (mut a, mut b) = handshake(1200);
        a.write(&[0x41u8; 1200]);
        let mut fx = CoreEffects::default();
        a.flush(&mut fx);
        let w = wire(&fx);
        assert_eq!(w.len(), 2);
        let eff = b.on_packet(&w[1].0, &w[1].1, 10);
        let acks = wire(&eff);
        assert_eq!(acks.len(), 1);
        let dp = decode_packet_full(&eff.datagrams[0]).expect("decode ack");
        assert_eq!(dp.header.ptype, ST_STATE);
        let bits = dp.sack.expect("乱序接收必须携带 SACK");
        assert_eq!(dp.header.ack_nr.wrapping_add(2), w[1].0.seq_nr);
        assert_eq!(bits[0] & 1, 1, "乱序包位图位必须置位");
    }

    #[test]
    fn receiver_no_sack_when_in_order() {
        let (mut a, mut b) = handshake(1202);
        a.write(b"AB");
        let mut fx = CoreEffects::default();
        a.flush(&mut fx);
        let w = wire(&fx);
        for (h, p) in &w {
            let eff = b.on_packet(h, p, 10);
            let dp = decode_packet_full(&eff.datagrams[0]).expect("decode ack");
            assert!(dp.sack.is_none(), "按序接收不得携带 SACK");
        }
    }

    #[test]
    fn selective_ack_removes_packet_and_counts_bytes() {
        let (mut a, mut b) = handshake(1204);
        a.now_ms = 100;
        a.write(&[0u8; 1200]);
        let mut fx = CoreEffects::default();
        a.flush(&mut fx);
        let w = wire(&fx);
        assert_eq!(w.len(), 2);
        let in_flight_before = a.in_flight;
        let eff = b.on_packet(&w[1].0, &w[1].1, 120);
        let cwnd_before = a.cwnd;
        let dp = decode_packet_full(&eff.datagrams[0]).expect("decode b ack");
        let sack = dp.sack.expect("b ack 带 SACK").to_vec();
        assert!(
            dp.header.ts_diff_micros != 0,
            "时间戳回声必须非零，否则 ledbat 被门控跳过"
        );
        let eff_a = a.on_packet_ext(&dp.header, &[], Some(&sack), 122);
        assert_eq!(a.outbuf.len(), 1, "被选择性 ack 的包必须移出 outbuf");
        assert!(a.in_flight < in_flight_before);
        assert!(a.cwnd > cwnd_before, "选择性 ack 的字节进入 ledbat");
        assert_eq!(eff_a.error, None);
    }

    #[test]
    fn selective_ack_triggers_fast_resend_of_gap() {
        let (mut a, mut b) = handshake(1208);
        a.cwnd = i64::from(a.mtu_floor as u32 * 8) * (1 << 16);
        a.write(&[0u8; 4000]);
        let mut fx = CoreEffects::default();
        a.flush(&mut fx);
        let w = wire(&fx);
        assert!(w.len() >= 7);
        let eff0 = b.on_packet(&w[0].0, &w[0].1, 10);
        let acks0 = wire(&eff0);
        a.on_packet(&acks0[0].0, &[], 11);
        let gap_seq = w[1].0.seq_nr;
        let mut eff_a = CoreEffects::default();
        let mut shrink_observed = false;
        for (h, p) in w.iter().skip(2) {
            let eff = b.on_packet(h, p, 12);
            for d in &eff.datagrams {
                let dp = decode_packet_full(d).expect("decode b ack");
                if let Some(sack) = dp.sack {
                    let pre = a.cwnd;
                    let mut round = CoreEffects::default();
                    a.process_ack(&dp.header, Some(sack), &mut round);
                    if !round.datagrams.is_empty() {
                        assert!(
                            a.cwnd < pre,
                            "SACK 丢失必须收缩 cwnd：pre={} post={}",
                            pre >> 16,
                            a.cwnd >> 16
                        );
                        shrink_observed = true;
                    }
                    eff_a.datagrams.extend(round.datagrams);
                }
            }
        }
        assert!(shrink_observed, "必须有一轮 SACK 触发快重传");
        let resends: Vec<u16> = eff_a
            .datagrams
            .iter()
            .filter_map(|d| decode_packet(d))
            .map(|(h, _)| h.seq_nr)
            .collect();
        assert!(
            resends.contains(&gap_seq),
            "SACK 洞必须触发快重传，实际 {resends:?}"
        );
        assert_eq!(a.fast_resend_seq, gap_seq.wrapping_add(1));
    }

    #[test]
    fn selective_ack_below_dup_limit_no_resend() {
        let (mut a, mut b) = handshake(1210);
        a.cwnd = i64::from(a.mtu_floor as u32 * 8) * (1 << 16);
        a.write(&[0u8; 3000]);
        let mut fx = CoreEffects::default();
        a.flush(&mut fx);
        let w = wire(&fx);
        let eff0 = b.on_packet(&w[0].0, &w[0].1, 10);
        let acks0 = wire(&eff0);
        a.on_packet(&acks0[0].0, &[], 11);
        let cwnd_before = a.cwnd;
        let outbuf_len = a.outbuf.len();
        let eff = b.on_packet(&w[2].0, &w[2].1, 12);
        let dp = decode_packet_full(&eff.datagrams[0]).expect("decode b ack");
        let sack = dp.sack.expect("乱序接收带 SACK").to_vec();
        let mut eff_a = CoreEffects::default();
        a.process_ack(&dp.header, Some(&sack), &mut eff_a);
        assert!(
            eff_a.datagrams.is_empty(),
            "dup 不足不得触发重传，实际 {:?}",
            eff_a
                .datagrams
                .iter()
                .filter_map(|d| decode_packet(d))
                .map(|(h, _)| h.seq_nr)
                .collect::<Vec<_>>()
        );
        assert_eq!(a.outbuf.len(), outbuf_len - 1, "选择 ack 仍移除包");
        assert!(a.cwnd > cwnd_before);
    }

    #[test]
    fn mtu_probe_ratchets_floor_on_ack() {
        let (mut a, mut b) = handshake(1212);
        assert_eq!(a.mtu_floor, MTU_FLOOR_INIT);
        assert_eq!(a.mtu_ceiling, MTU_CEILING_INIT);
        assert_eq!(a.mtu, MTU);
        a.cwnd = i64::from(a.mtu_floor as u32 * 8) * (1 << 16);
        a.write(&[0x55u8; 3000]);
        let mut fx = CoreEffects::default();
        a.flush(&mut fx);
        let w = wire(&fx);
        assert_eq!(a.mtu_seq, w[0].0.seq_nr, "首包必须是探测包");
        assert_eq!(fx.datagrams[0].len(), a.mtu, "探测包尺寸 = 区间中点");
        let eff_b = b.on_packet(&w[0].0, &w[0].1, 10);
        let acks = wire(&eff_b);
        a.on_packet(&acks[0].0, &[], 12);
        assert_eq!(a.mtu_floor, MTU, "探测成功 floor 棘轮到探测尺寸");
        assert_eq!(a.mtu, (MTU + MTU_CEILING_INIT) / 2);
        assert_eq!(a.mtu_seq, 0);
    }

    #[test]
    fn mtu_probe_timeout_shrinks_ceiling_without_cwnd_cut() {
        let (mut a, mut b) = handshake(1216);
        a.cwnd = i64::from(a.mtu_floor as u32 * 8) * (1 << 16);
        a.write(&vec![0x55u8; a.mtu - HEADER_LEN]);
        let mut fx = CoreEffects::default();
        a.flush(&mut fx);
        assert_eq!(fx.datagrams.len(), 1);
        assert_eq!(a.mtu_seq, a.seq_nr.wrapping_sub(1));
        let cwnd_before = a.cwnd;
        let mut now = 11u64;
        now += a.current_timeout_ms() + 1;
        let tick = a.tick(now);
        assert_eq!(tick.datagrams.len(), 1, "探测超时仍重发");
        assert_eq!(a.num_timeouts, 0, "仅探测超时不计入重传计数");
        assert_eq!(a.cwnd, cwnd_before, "仅探测超时不收缩 cwnd");
        assert_eq!(a.mtu_ceiling, MTU - 1);
        assert_eq!(a.mtu, (MTU_FLOOR_INIT + MTU - 1) / 2);
        assert_eq!(a.mtu_seq, 0);
        let _ = b;
    }

    #[test]
    fn probe_loss_via_predecessor_dup_acks_shrinks_ceiling() {
        let (mut a, mut b) = handshake(1220);
        a.cwnd = i64::from(a.mtu_floor as u32 * 8) * (1 << 16);
        a.write(&[0x55u8; 3000]);
        let mut fx = CoreEffects::default();
        a.flush(&mut fx);
        assert_eq!(a.mtu_seq, a.seq_nr.wrapping_sub(fx.datagrams.len() as u16));
        let probe_seq = a.mtu_seq;
        let ceiling_before = a.mtu_ceiling;
        let dup = UtpHeader {
            ptype: ST_STATE,
            conn_id: a.recv_id,
            ts_micros: 0,
            ts_diff_micros: 0,
            wnd_size: RECV_BUFFER_CAP as u32,
            seq_nr: 0,
            ack_nr: probe_seq.wrapping_sub(1),
        };
        let mut resend_seen = false;
        for i in 1..=3 {
            let eff = a.on_packet(&dup, &[], 10 + i);
            if !eff.datagrams.is_empty() {
                resend_seen = true;
            }
        }
        assert!(resend_seen, "三次重复 ack 触发快重传");
        assert_eq!(a.mtu_seq, 0);
        assert!(
            a.mtu_ceiling < ceiling_before,
            "探测包快重传路径必须收缩 ceiling"
        );
        let _ = b;
    }

    #[test]
    fn rto_shape_syn_floor_and_backoff_cap() {
        let (fresh, _) = UtpCore::connect(0, 99, 1);
        assert_eq!(fresh.current_timeout_ms(), CONNECT_TIMEOUT_MS);
        let (mut a, _b) = handshake(1224);
        assert_eq!(a.current_timeout_ms(), MIN_RTO_MS);
        a.num_timeouts = 1;
        assert_eq!(a.current_timeout_ms(), MIN_RTO_MS + 1000);
        a.num_timeouts = 3;
        assert_eq!(a.current_timeout_ms(), MIN_RTO_MS + 4000);
        a.num_timeouts = TIMEOUT_BACKOFF_CAP_NUM;
        assert_eq!(a.current_timeout_ms(), MAX_TIMEOUT_MS);
        a.rto_ms = 59_000;
        a.num_timeouts = 2;
        assert_eq!(a.current_timeout_ms(), MAX_TIMEOUT_MS);
    }

    #[test]
    fn rtt_samples_smooth_into_rto_base() {
        let (mut a, mut b) = handshake(1226);
        a.write(b"hello");
        let mut fx = CoreEffects::default();
        a.flush(&mut fx);
        let w = wire(&fx);
        let eff_b = b.on_packet(&w[0].0, &w[0].1, 30);
        let acks = wire(&eff_b);
        a.on_packet(&acks[0].0, &[], 30 + 42);
        assert_eq!(a.rtt_avg.num_samples(), 2);
        assert_eq!(a.rtt_avg.mean(), 36);
        assert_eq!(a.rto_ms, MIN_RTO_MS, "平滑基线受 MIN_RTO 钳制");
    }

    #[test]
    fn nagle_holds_second_undersized_until_first_acked() {
        let (mut a, mut b) = handshake(1300);
        a.write(&[0x11u8; 2500]);
        let mut fx = CoreEffects::default();
        a.flush(&mut fx);
        let w = wire(&fx);
        assert_eq!(w.len(), 4, "990 + 528*2 + 454 尾段，首个欠尺寸包直接上线");
        assert_eq!(
            a.nagle_seq_nr,
            a.seq_nr.wrapping_sub(1),
            "欠尺寸包登记 nagle_seq_nr"
        );
        assert!(a.nagle_packet.is_none(), "首个欠尺寸包不得扣留");
        a.write(&[0x22u8; 100]);
        let mut fx2 = CoreEffects::default();
        a.flush(&mut fx2);
        assert!(
            fx2.datagrams.is_empty(),
            "在飞欠尺寸包未 ack 前第二个欠尺寸包必须扣留"
        );
        let held = a.nagle_packet.as_ref().expect("扣留包在位");
        assert_eq!(held.payload.len(), 100);
        let held_seq = held.seq;
        assert_eq!(held_seq, a.seq_nr);
        let mut all_in_order = 0usize;
        for (h, p) in &w {
            let eff = b.on_packet(h, p, 40 + all_in_order as u64);
            all_in_order += 1;
            let last = eff.datagrams.last().cloned();
            if all_in_order == w.len() {
                let ack = last.expect("末包 ack");
                let (ah, _) = decode_packet(&ack).expect("decode ack");
                let eff_a = a.on_packet(&ah, &[], 60);
                assert!(
                    eff_a.window_opened,
                    "nagle_seq_nr 被 ack 追平必须触发 window_opened"
                );
            }
        }
        assert_eq!(a.in_flight, 0);
        assert!(a.nagle_packet.is_some(), "ack 后扣留包等待 flush 释放");
        let mut fx3 = CoreEffects::default();
        a.flush(&mut fx3);
        let w3 = wire(&fx3);
        assert_eq!(w3.len(), 1, "扣留包 ack 后释放");
        assert_eq!(w3[0].0.seq_nr, held_seq);
        assert_eq!(w3[0].1, &[0x22u8; 100]);
    }

    #[test]
    fn nagle_appends_bytes_to_held_packet() {
        let (mut a, mut b) = handshake(1302);
        a.write(&[0x11u8; 2500]);
        let mut fx = CoreEffects::default();
        a.flush(&mut fx);
        let w = wire(&fx);
        assert_eq!(w.len(), 4);
        a.write(&[0x22u8; 100]);
        let mut fx2 = CoreEffects::default();
        a.flush(&mut fx2);
        assert!(fx2.datagrams.is_empty());
        let held_seq = a.nagle_packet.as_ref().expect("首次扣留").seq;
        a.write(&[0x33u8; 1000]);
        let mut fx3 = CoreEffects::default();
        a.flush(&mut fx3);
        let w3 = wire(&fx3);
        assert_eq!(
            w3.len(),
            2,
            "扣留包续写 428 字节填满 548 上线，下一满包 528 上线，44 字节尾段二次扣留"
        );
        assert_eq!(w3[0].1.len(), 528, "扣留包续写后填满 allocated 上线");
        assert_eq!(w3[0].0.seq_nr, held_seq, "续写保持原序号且实发后序号递增");
        assert_eq!(w3[1].1.len(), 528);
        assert_eq!(w3[1].0.seq_nr, held_seq.wrapping_add(1));
        let held = a.nagle_packet.as_ref().expect("44 字节二次扣留");
        assert_eq!(
            held.payload.len(),
            1000 - 428 - 528,
            "首写 100 已全部进续写"
        );
        for (h, p) in &w {
            let eff = b.on_packet(h, p, 40);
            if let Some(ack) = eff.datagrams.last().cloned() {
                let (ah, _) = decode_packet(&ack).expect("decode ack");
                a.on_packet(&ah, &[], 60);
            }
        }
        let mut fx4 = CoreEffects::default();
        a.flush(&mut fx4);
        let w4 = wire(&fx4);
        assert_eq!(w4.len(), 1, "ack 后扣留包上线");
        assert_eq!(w4[0].1.len(), 44);
    }

    #[test]
    fn nagle_flushes_held_packet_on_finish() {
        let (mut a, _b) = handshake(1304);
        a.write(&[0x11u8; 2500]);
        let mut fx = CoreEffects::default();
        a.flush(&mut fx);
        assert_eq!(wire(&fx).len(), 4);
        a.write(&[0x22u8; 100]);
        let mut fx2 = CoreEffects::default();
        a.flush(&mut fx2);
        assert!(fx2.datagrams.is_empty());
        a.finish();
        let mut fx3 = CoreEffects::default();
        a.flush(&mut fx3);
        let w3 = wire(&fx3);
        assert_eq!(w3.len(), 2, "finish 强制冲刷扣留包 + FIN");
        assert_eq!(w3[0].0.ptype, ST_DATA);
        assert_eq!(w3[0].1, &[0x22u8; 100]);
        assert_eq!(w3[1].0.ptype, ST_FIN);
        assert!(a.nagle_packet.is_none());
        assert_eq!(a.phase, UtpPhase::FinSent);
    }

    #[test]
    fn nagle_held_bytes_count_as_write_pending() {
        let (mut a, _b) = handshake(1306);
        a.write(&[0x11u8; 2500]);
        let mut fx = CoreEffects::default();
        a.flush(&mut fx);
        let sent_bytes: usize = wire(&fx).iter().map(|d| d.1.len()).sum();
        assert_eq!(sent_bytes, 2500);
        a.write(&[0x22u8; 100]);
        let mut fx2 = CoreEffects::default();
        a.flush(&mut fx2);
        assert!(fx2.datagrams.is_empty(), "扣留不上线");
        assert_eq!(
            a.write_pending(),
            2500 + 100 - sent_bytes,
            "write_pending 必须覆盖扣留中的字节"
        );
    }

    #[test]
    fn their_delay_and_drift_compensation_align() {
        let (mut a, _b) = handshake(1308);
        assert_eq!(
            a.delay_hist.base(),
            4_000,
            "synack 时间戳回声（b.accept reply）初始化我方基线"
        );
        let recv_id = a.recv_id;
        let acked = a.acked_seq_nr;
        let make = |ts_micros: u32, ts_diff: u32, seq: u16| UtpHeader {
            ptype: ST_STATE,
            conn_id: recv_id,
            ts_micros,
            ts_diff_micros: ts_diff,
            wnd_size: RECV_BUFFER_CAP as u32,
            seq_nr: seq,
            ack_nr: acked,
        };
        let ack1 = make(296_967_296, 40_000, 0);
        a.on_packet(&ack1, &[], 2000);
        assert_eq!(
            a.their_delay_hist.base(),
            4_000_000_000,
            "reply_micro 首样本建立 their 基线（回绕域）"
        );
        assert_eq!(a.delay_hist.base(), 4_000, "上升样本不移动我方基线");
        let ack2 = make(296_962_296, 45_000, 0);
        a.on_packet(&ack2, &[], 2001);
        assert_eq!(
            a.their_delay_hist.base(),
            4_000_000_000,
            "上升样本不移动基线"
        );
        let ack3 = make(296_974_296, 45_000, 0);
        a.on_packet(&ack3, &[], 2002);
        assert_eq!(
            a.their_delay_hist.base(),
            3_999_995_000,
            "对方时间戳前跳 → reply 微降 5000 → their 基线下移"
        );
        assert_eq!(
            a.delay_hist.base(),
            9_000,
            "时钟漂移补偿：their 基线下移 5000 → 我方基线上移 5000"
        );
    }

    #[test]
    fn delay_ring_min_feeds_ledbat_and_delay_anchors() {
        let (mut a, mut b) = handshake(1310);
        a.now_ms = 100;
        a.write(&[0x11u8; 1200]);
        let mut fx = CoreEffects::default();
        a.flush(&mut fx);
        let w = wire(&fx);
        assert_eq!(w.len(), 2);
        let eff_b = b.on_packet(&w[0].0, &w[0].1, 120);
        let acks = wire(&eff_b);
        a.on_packet(&acks[0].0, &[], 132);
        assert_eq!(a.delay_sample_ring[0], 0, "首样本即基线");
        assert_eq!(a.send_delay(), 0);
        assert!(
            a.recv_delay() > 0,
            "recv_delay = min(their_delay, min_rtt) 必须取到对方时延估计"
        );
        let recv_id = a.recv_id;
        let acked = a.acked_seq_nr;
        let dup = |ts_diff: u32, seq: u16| UtpHeader {
            ptype: ST_STATE,
            conn_id: recv_id,
            ts_micros: 500_000,
            ts_diff_micros: ts_diff,
            wnd_size: RECV_BUFFER_CAP as u32,
            seq_nr: seq,
            ack_nr: acked,
        };
        a.on_packet(&dup(14_000, 0), &[], 124);
        assert_eq!(
            a.delay_sample_ring[1], 16_000,
            "ack 样本 20k − synack 回声基线 4k"
        );
        assert_eq!(a.delay_sample_ring[2], 10_000, "dup 样本 14k − 基线 4k");
        assert_eq!(
            a.delay_sample_ring.iter().copied().min(),
            Some(0),
            "环最小值锚定 ledbat 输入"
        );
    }
}
