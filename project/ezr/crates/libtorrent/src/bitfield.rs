#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Bitfield {
    bits: usize,
    bytes: Vec<u8>,
}

impl Bitfield {
    pub fn new(bits: usize) -> Self {
        Self {
            bits,
            bytes: vec![0u8; bits.div_ceil(8)],
        }
    }

    pub fn from_bytes(bits: usize, bytes: Vec<u8>) -> Option<Self> {
        if bytes.len() != bits.div_ceil(8) {
            return None;
        }
        let mut bf = Self { bits, bytes };
        bf.mask_tail();
        Some(bf)
    }

    fn mask_tail(&mut self) {
        if self.bits % 8 != 0 {
            let last = self.bytes.len() - 1;
            let invalid = 8 - self.bits % 8;
            let mask = !((1u16 << invalid) as u8 - 1);
            self.bytes[last] &= mask;
        }
    }

    pub fn len(&self) -> usize {
        self.bits
    }

    pub fn is_empty(&self) -> bool {
        self.bits == 0
    }

    pub fn set(&mut self, bit: usize) {
        if bit < self.bits {
            self.bytes[bit / 8] |= 1 << (7 - bit % 8);
        }
    }

    pub fn unset(&mut self, bit: usize) {
        if bit < self.bits {
            self.bytes[bit / 8] &= !(1 << (7 - bit % 8));
        }
    }

    pub fn has(&self, bit: usize) -> bool {
        bit < self.bits && (self.bytes[bit / 8] >> (7 - bit % 8)) & 1 == 1
    }

    pub fn count_ones(&self) -> usize {
        self.bytes.iter().map(|b| b.count_ones() as usize).sum()
    }

    pub fn count_zeros(&self) -> usize {
        self.bits - self.count_ones()
    }

    pub fn all_set(&self) -> bool {
        self.count_ones() == self.bits
    }

    pub fn none_set(&self) -> bool {
        self.count_ones() == 0
    }

    pub fn ones(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.bits).filter(|&i| self.has(i))
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn or_with(&mut self, other: &Bitfield) {
        for (slot, src) in self.bytes.iter_mut().zip(other.bytes.iter()) {
            *slot |= src;
        }
        self.mask_tail();
    }

    pub fn union_count(&self, other: &Bitfield) -> usize {
        self.bytes
            .iter()
            .zip(other.bytes.iter())
            .map(|(a, b)| (a | b).count_ones() as usize)
            .sum()
    }

    pub fn intersect_count(&self, other: &Bitfield) -> usize {
        self.bytes
            .iter()
            .zip(other.bytes.iter())
            .map(|(a, b)| (a & b).count_ones() as usize)
            .sum()
    }

    pub fn missing_from<'a>(&'a self, other: &'a Bitfield) -> impl Iterator<Item = usize> + 'a {
        (0..self.bits.min(other.bits)).filter(move |&i| other.has(i) && !self.has(i))
    }

    pub fn set_bytes(&mut self, bytes: Vec<u8>) -> bool {
        if bytes.len() != self.bytes.len() {
            return false;
        }
        self.bytes = bytes;
        self.mask_tail();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_get_unset_roundtrip() {
        let mut bf = Bitfield::new(10);
        bf.set(0);
        bf.set(9);
        assert!(bf.has(0) && bf.has(9));
        assert_eq!(bf.count_ones(), 2);
        bf.unset(0);
        assert!(!bf.has(0));
        assert!(!bf.has(10));
    }

    #[test]
    fn tail_bits_masked() {
        let mut bf = Bitfield::new(3);
        assert!(bf.set_bytes(vec![0xff]));
        assert_eq!(bf.count_ones(), 3);
        assert!(bf.all_set());
    }

    #[test]
    fn from_bytes_len_mismatch_rejected() {
        assert!(Bitfield::from_bytes(9, vec![0, 0]).is_some());
        assert!(Bitfield::from_bytes(16, vec![0, 0]).is_some());
        assert!(Bitfield::from_bytes(9, vec![0, 0, 0]).is_none());
        assert!(Bitfield::from_bytes(1, vec![]).is_none());
    }

    #[test]
    fn set_bytes_len_mismatch_rejected() {
        let mut bf = Bitfield::new(16);
        assert!(!bf.set_bytes(vec![0]));
        assert!(bf.set_bytes(vec![0, 0]));
    }

    #[test]
    fn counts_and_iterators() {
        let mut a = Bitfield::new(8);
        a.set(1);
        a.set(2);
        let mut b = Bitfield::new(8);
        b.set(2);
        b.set(3);
        assert_eq!(a.union_count(&b), 3);
        assert_eq!(a.intersect_count(&b), 1);
        assert_eq!(a.missing_from(&b).collect::<Vec<_>>(), vec![3]);
        let mut c = a.clone();
        c.or_with(&b);
        assert_eq!(c.ones().collect::<Vec<_>>(), vec![1, 2, 3]);
    }
}
