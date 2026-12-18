use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::Mutex;

pub const BLOCKED: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
struct CidrRule {
    network: IpAddr,
    prefix: u8,
    flags: u32,
}

#[derive(Debug)]
pub struct IpFilter {
    exact: Mutex<HashSet<IpAddr>>,
    cidr: Mutex<Vec<CidrRule>>,
    default_flags: u32,
}

impl Default for IpFilter {
    fn default() -> Self {
        IpFilter::new()
    }
}

impl IpFilter {
    pub fn new() -> IpFilter {
        IpFilter {
            exact: Mutex::new(HashSet::new()),
            cidr: Mutex::new(Vec::new()),
            default_flags: 0,
        }
    }

    pub fn add_rule(&self, addr: IpAddr, flags: u32) {
        self.exact.lock().unwrap().insert(addr);
        let _ = flags;
        let _ = &self.default_flags;
    }

    pub fn add_cidr(&self, network: IpAddr, prefix: u8, flags: u32) -> bool {
        let bits = match network {
            IpAddr::V4(_) => 32,
            IpAddr::V6(_) => 128,
        };
        if prefix > bits {
            return false;
        }
        let normalized = normalize_network(network, prefix);
        self.cidr.lock().unwrap().push(CidrRule {
            network: normalized,
            prefix,
            flags,
        });
        true
    }

    pub fn add_cidr_str(&self, text: &str, flags: u32) -> bool {
        let Some((net, prefix)) = parse_cidr(text) else {
            return false;
        };
        self.add_cidr(net, prefix, flags)
    }

    pub fn remove_rule(&self, addr: IpAddr) -> bool {
        self.exact.lock().unwrap().remove(&addr)
    }

    pub fn access(&self, addr: IpAddr) -> u32 {
        if self.exact.lock().unwrap().contains(&addr) {
            return BLOCKED;
        }
        for rule in self.cidr.lock().unwrap().iter() {
            if cidr_contains(rule, addr) {
                return rule.flags;
            }
        }
        0
    }

    pub fn blocked(&self, addr: IpAddr) -> bool {
        self.access(addr) != 0
    }

    pub fn len(&self) -> usize {
        self.exact.lock().unwrap().len() + self.cidr.lock().unwrap().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn bulk_add(&self, addrs: impl IntoIterator<Item = IpAddr>) {
        let mut exact = self.exact.lock().unwrap();
        for addr in addrs {
            exact.insert(addr);
        }
    }
}

fn normalize_network(addr: IpAddr, prefix: u8) -> IpAddr {
    match addr {
        IpAddr::V4(v4) => {
            let bits = u32::from(v4);
            let host_bits = 32 - u32::from(prefix);
            let mask = if host_bits == 32 {
                0
            } else {
                u32::MAX << host_bits
            };
            IpAddr::V4(Ipv4Addr::from(bits & mask))
        }
        IpAddr::V6(v6) => {
            let bits = u128::from(v6);
            let host_bits = 128 - u32::from(prefix);
            let mask = if host_bits == 128 {
                0
            } else {
                u128::MAX << host_bits
            };
            IpAddr::V6(Ipv6Addr::from(bits & mask))
        }
    }
}

fn cidr_contains(rule: &CidrRule, addr: IpAddr) -> bool {
    match (rule.network, addr) {
        (IpAddr::V4(net), IpAddr::V4(ip)) => {
            let host_bits = 32 - u32::from(rule.prefix);
            let mask = if host_bits == 32 {
                0
            } else {
                u32::MAX << host_bits
            };
            (u32::from(net) & mask) == (u32::from(ip) & mask)
        }
        (IpAddr::V6(net), IpAddr::V6(ip)) => {
            let host_bits = 128 - u32::from(rule.prefix);
            let mask = if host_bits == 128 {
                0
            } else {
                u128::MAX << host_bits
            };
            (u128::from(net) & mask) == (u128::from(ip) & mask)
        }
        _ => false,
    }
}

fn parse_cidr(text: &str) -> Option<(IpAddr, u8)> {
    let (net, prefix) = text.split_once('/')?;
    let addr: IpAddr = net.parse().ok()?;
    let prefix: u8 = prefix.parse().ok()?;
    let bits = match addr {
        IpAddr::V4(_) => 32,
        IpAddr::V6(_) => 128,
    };
    if prefix > bits {
        return None;
    }
    Some((addr, prefix))
}

#[derive(Clone, Debug)]
pub struct BloomFilter {
    bits: Vec<u8>,
    m: usize,
    k: usize,
}

impl BloomFilter {
    pub fn new(size_bytes: usize, hash_count: usize) -> BloomFilter {
        BloomFilter {
            bits: vec![0u8; size_bytes.max(1)],
            m: size_bytes.max(1) * 8,
            k: hash_count.max(1),
        }
    }

    fn indexes(&self, item: &[u8]) -> Vec<usize> {
        let mut h1 = 0xcbf2_9ce4_8422_2325u64;
        for b in item {
            h1 ^= u64::from(*b);
            h1 = h1.wrapping_mul(0x1000_0000_01b3);
        }
        let mut h2 = 0x9e37_79b9_7f4a_7c15u64;
        for b in item {
            h2 = h2
                .wrapping_add(u64::from(*b))
                .wrapping_mul(0x2545_f491_4f6c_dd1d);
            h2 ^= h2 >> 47;
        }
        (0..self.k)
            .map(|i| {
                let combined = h1.wrapping_add((i as u64).wrapping_mul(h2));
                (combined % self.m as u64) as usize
            })
            .collect()
    }

    pub fn add(&mut self, item: &[u8]) {
        for idx in self.indexes(item) {
            self.bits[idx / 8] |= 1 << (idx % 8);
        }
    }

    pub fn may_contain(&self, item: &[u8]) -> bool {
        self.indexes(item)
            .iter()
            .all(|&idx| self.bits[idx / 8] >> (idx % 8) & 1 == 1)
    }

    pub fn set_bits(&self) -> u32 {
        self.bits.iter().map(|b| b.count_ones() as u32).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_rules_block_and_unblock() {
        let f = IpFilter::new();
        let ip: IpAddr = "10.1.2.3".parse().unwrap();
        assert!(!f.blocked(ip));
        f.add_rule(ip, BLOCKED);
        assert!(f.blocked(ip));
        assert_eq!(f.access(ip), BLOCKED);
        assert!(f.remove_rule(ip));
        assert!(!f.blocked(ip));
    }

    #[test]
    fn cidr_v4_membership_and_boundary() {
        let f = IpFilter::new();
        assert!(f.add_cidr_str("10.0.0.0/8", BLOCKED));
        assert!(f.blocked("10.255.0.1".parse().unwrap()));
        assert!(!f.blocked("11.0.0.1".parse().unwrap()));
        assert!(f.blocked("10.0.0.0".parse().unwrap()));
        assert!(!f.blocked("9.255.255.255".parse().unwrap()));
        assert!(!f.add_cidr_str("10.0.0.0/33", BLOCKED), "前缀越界拒绝");
        assert!(!f.add_cidr_str("not-a-cidr", BLOCKED));
    }

    #[test]
    fn cidr_v6_membership() {
        let f = IpFilter::new();
        assert!(f.add_cidr_str("2001:db8::/32", BLOCKED));
        assert!(f.blocked("2001:db8::1".parse().unwrap()));
        assert!(!f.blocked("2001:db9::1".parse().unwrap()));
        assert!(!f.blocked("::1".parse().unwrap()));
    }

    #[test]
    fn host_bits_normalized_on_add() {
        let f = IpFilter::new();
        assert!(f.add_cidr_str("10.1.2.3/8", BLOCKED));
        assert!(
            f.blocked("10.200.0.1".parse().unwrap()),
            "非零主机位归一化到网络前缀"
        );
    }

    #[test]
    fn bulk_add_and_len() {
        let f = IpFilter::new();
        f.bulk_add(["127.0.0.1".parse().unwrap(), "127.0.0.1".parse().unwrap()]);
        assert_eq!(f.len(), 1);
        assert!(!f.is_empty());
        assert!(f.add_cidr_str("192.168.0.0/16", BLOCKED));
        assert_eq!(f.len(), 2);
    }

    #[test]
    fn bloom_filter_membership_semantics() {
        let mut bf = BloomFilter::new(32, 4);
        let key = b"sample-infohash";
        assert!(!bf.may_contain(key));
        bf.add(key);
        assert!(bf.may_contain(key));
        assert!(bf.set_bits() >= 4, "k 次散列至少置 4 位");
        assert!(!bf.may_contain(b"absent"));
    }
}
