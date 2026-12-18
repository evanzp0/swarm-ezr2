use std::fmt;
use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Int(i64),
    Str(Vec<u8>),
    List(Vec<Entry>),
    Dict(Vec<(Vec<u8>, Entry)>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BencodeError(pub String);

impl fmt::Display for BencodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bencode: {}", self.0)
    }
}

impl std::error::Error for BencodeError {}

const MAX_DEPTH: usize = 64;
const MAX_ITEM_LEN: usize = 64 * 1024 * 1024;

impl Entry {
    pub fn str(s: &str) -> Entry {
        Entry::Str(s.as_bytes().to_vec())
    }

    pub fn int(v: i64) -> Entry {
        Entry::Int(v)
    }

    pub fn list(items: Vec<Entry>) -> Entry {
        Entry::List(items)
    }

    pub fn get(&self, key: &str) -> Option<&Entry> {
        match self {
            Entry::Dict(pairs) => pairs
                .iter()
                .find(|(k, _)| k.as_slice() == key.as_bytes())
                .map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn insert(&mut self, key: &str, value: Entry) {
        if let Entry::Dict(pairs) = self {
            let kb = key.as_bytes().to_vec();
            if let Some(slot) = pairs.iter_mut().find(|(k, _)| *k == kb) {
                slot.1 = value;
            } else {
                pairs.push((kb, value));
            }
        }
    }

    pub fn as_int(&self) -> Option<i64> {
        match self {
            Entry::Int(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_str_bytes(&self) -> Option<&[u8]> {
        match self {
            Entry::Str(v) => Some(v.as_slice()),
            _ => None,
        }
    }

    pub fn as_str_lossy(&self) -> Option<String> {
        self.as_str_bytes()
            .map(|b| String::from_utf8_lossy(b).into_owned())
    }

    pub fn as_list(&self) -> Option<&[Entry]> {
        match self {
            Entry::List(v) => Some(v.as_slice()),
            _ => None,
        }
    }

    pub fn as_dict(&self) -> Option<&[(Vec<u8>, Entry)]> {
        match self {
            Entry::Dict(v) => Some(v.as_slice()),
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn peek(&self) -> Option<u8> {
        self.data.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Some(b)
    }

    fn err<T>(&self, msg: &str) -> Result<T, BencodeError> {
        Err(BencodeError(format!("{msg} at {}", self.pos)))
    }

    fn take_int(&mut self) -> Result<i64, BencodeError> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.bump();
        }
        let digits_start = self.pos;
        while self.peek().is_some_and(|b| b.is_ascii_digit()) {
            self.bump();
        }
        if self.pos == digits_start {
            return self.err("整数缺数字");
        }
        if self.pos - digits_start > 1 && self.data[digits_start] == b'0' {
            return self.err("整数带前导零");
        }
        let text = std::str::from_utf8(&self.data[start..self.pos])
            .map_err(|_| BencodeError(format!("整数段非 ASCII at {start}")))?;
        i64::from_str_radix(text, 10).map_err(|_| BencodeError(format!("整数溢出 at {start}")))
    }

    fn take_str(&mut self) -> Result<Vec<u8>, BencodeError> {
        let len = self.take_int()?;
        if len < 0 {
            return self.err("字符串长度为负");
        }
        let len = usize::try_from(len).unwrap_or(MAX_ITEM_LEN + 1);
        if len > MAX_ITEM_LEN {
            return self.err("字符串长度超限");
        }
        if self.bump() != Some(b':') {
            return self.err("字符串缺冒号分隔");
        }
        if self.data.len() - self.pos < len {
            return self.err("字符串数据被截断");
        }
        let out = self.data[self.pos..self.pos + len].to_vec();
        self.pos += len;
        Ok(out)
    }

    fn take_value(&mut self, depth: usize) -> Result<Entry, BencodeError> {
        self.take_value_tracked(depth).map(|(entry, _)| entry)
    }

    fn take_value_tracked(&mut self, depth: usize) -> Result<(Entry, Range<usize>), BencodeError> {
        if depth > MAX_DEPTH {
            return self.err("嵌套深度超限");
        }
        let start = self.pos;
        let entry = match self.peek() {
            Some(b'i') => {
                self.bump();
                let v = self.take_int()?;
                if self.bump() != Some(b'e') {
                    return self.err("整数缺终止符");
                }
                Entry::Int(v)
            }
            Some(b'l') => {
                self.bump();
                let mut items = Vec::new();
                while self.peek() != Some(b'e') {
                    items.push(self.take_value(depth + 1)?);
                }
                self.bump();
                Entry::List(items)
            }
            Some(b'd') => {
                self.bump();
                let mut pairs: Vec<(Vec<u8>, Entry)> = Vec::new();
                while self.peek() != Some(b'e') {
                    let key = self.take_str()?;
                    let value = self.take_value(depth + 1)?;
                    if let Some(slot) = pairs.iter_mut().find(|(k, _)| *k == key) {
                        slot.1 = value;
                    } else {
                        pairs.push((key, value));
                    }
                }
                self.bump();
                Entry::Dict(pairs)
            }
            Some(b'0'..=b'9') => Entry::Str(self.take_str()?),
            Some(_) => return self.err("未知记号"),
            None => return self.err("数据提前结束"),
        };
        Ok((entry, start..self.pos))
    }

    fn take_root(&mut self) -> Result<(Entry, Option<Range<usize>>), BencodeError> {
        if self.peek() != Some(b'd') {
            let (entry, _) = self.take_value_tracked(0)?;
            return Ok((entry, None));
        }
        self.bump();
        let mut pairs: Vec<(Vec<u8>, Entry)> = Vec::new();
        let mut info_span = None;
        while self.peek() != Some(b'e') {
            let key = self.take_str()?;
            let (value, span) = self.take_value_tracked(1)?;
            if key.as_slice() == b"info" {
                info_span = Some(span);
            }
            if let Some(slot) = pairs.iter_mut().find(|(k, _)| *k == key) {
                slot.1 = value;
            } else {
                pairs.push((key, value));
            }
        }
        self.bump();
        Ok((Entry::Dict(pairs), info_span))
    }
}

pub fn decode(data: &[u8]) -> Result<Entry, BencodeError> {
    let (entry, span) = decode_with_span(data)?;
    if span.end != data.len() {
        return Err(BencodeError(format!("尾部垃圾字节 at {}", span.end)));
    }
    Ok(entry)
}

pub fn decode_with_span(data: &[u8]) -> Result<(Entry, Range<usize>), BencodeError> {
    let mut cur = Cursor { data, pos: 0 };
    let entry = cur.take_value(0)?;
    let span = 0..cur.pos;
    Ok((entry, span))
}

pub fn decode_with_info_span(data: &[u8]) -> Result<(Entry, Option<Range<usize>>), BencodeError> {
    let mut cur = Cursor { data, pos: 0 };
    let (root, info_span) = cur.take_root()?;
    if cur.pos != data.len() {
        return Err(BencodeError(format!("尾部垃圾字节 at {}", cur.pos)));
    }
    Ok((root, info_span))
}

pub fn encode(entry: &Entry) -> Vec<u8> {
    let mut out = Vec::new();
    encode_into(entry, &mut out);
    out
}

fn encode_into(entry: &Entry, out: &mut Vec<u8>) {
    match entry {
        Entry::Int(v) => {
            out.push(b'i');
            out.extend_from_slice(v.to_string().as_bytes());
            out.push(b'e');
        }
        Entry::Str(v) => {
            out.extend_from_slice(v.len().to_string().as_bytes());
            out.push(b':');
            out.extend_from_slice(v);
        }
        Entry::List(items) => {
            out.push(b'l');
            for item in items {
                encode_into(item, out);
            }
            out.push(b'e');
        }
        Entry::Dict(pairs) => {
            out.push(b'd');
            for (key, value) in pairs {
                encode_into(&Entry::Str(key.clone()), out);
                encode_into(value, out);
            }
            out.push(b'e');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn int_round_trip() {
        let data = b"i42e";
        assert_eq!(decode(data).unwrap(), Entry::Int(42));
        assert_eq!(encode(&Entry::Int(-7)), b"i-7e".to_vec());
    }

    #[test]
    fn string_round_trip() {
        let (entry, _) = decode_with_span(b"4:spam").unwrap();
        assert_eq!(entry, Entry::Str(b"spam".to_vec()));
        assert_eq!(
            encode(&Entry::Str(vec![0, 159, 146, 150])),
            b"4:\x00\x9f\x92\x96".to_vec()
        );
    }

    #[test]
    fn list_and_dict_round_trip() {
        let src = b"d3:bar4:spam3:fooli1ei2eee";
        let entry = decode(src).unwrap();
        let foo = entry.get("foo").and_then(|v| v.as_list()).unwrap();
        assert_eq!(foo[0].as_int(), Some(1));
        assert_eq!(foo[1].as_int(), Some(2));
        let re = encode(&entry);
        let back = decode(&re).unwrap();
        assert_eq!(entry, back);
    }

    #[test]
    fn dict_preserves_insertion_order() {
        let src = b"d2:zzi1e2:abi2ee";
        let entry = decode(src).unwrap();
        let pairs = entry.as_dict().unwrap();
        assert_eq!(pairs[0].0, b"zz".to_vec());
        assert_eq!(pairs[1].0, b"ab".to_vec());
    }

    #[test]
    fn duplicate_keys_keep_last_value() {
        let entry = decode(b"d1:ai1e1:ai2ee").unwrap();
        assert_eq!(entry.get("a").and_then(|v| v.as_int()), Some(2));
        assert_eq!(entry.as_dict().unwrap().len(), 1);
    }

    #[test]
    fn info_span_is_exact_bytes() {
        let src = b"d4:infod4:name4:file6:lengthi9eee";
        let (root, span) = decode_with_info_span(src).unwrap();
        let span = span.expect("info span");
        assert_eq!(&src[span.clone()], b"d4:name4:file6:lengthi9ee");
        let info = decode(&src[span]).unwrap();
        assert_eq!(info, root.get("info").unwrap().clone());
    }

    #[test]
    fn info_span_absent_for_non_dict_root() {
        let (_, span) = decode_with_info_span(b"i3e").unwrap();
        assert!(span.is_none());
    }

    #[test]
    fn rejects_malformed_inputs() {
        assert!(decode(b"i e").is_err());
        assert!(decode(b"i12").is_err());
        assert!(decode(b"3:ab").is_err());
        assert!(decode(b"3:abce").is_err());
        assert!(decode(b"x").is_err());
        assert!(decode(b"").is_err());
        assert!(decode(b"l1:a1:b").is_err());
        assert!(decode(b"i01e").is_err());
        assert!(decode(b"i3ei4e").is_err());
    }

    #[test]
    fn deep_nesting_rejected() {
        let mut data = vec![b'l'; 80];
        data.push(b'e');
        assert!(decode(&data).is_err());
    }
}
