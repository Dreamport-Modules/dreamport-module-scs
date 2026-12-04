//! DreamportInflateWalk.cs: raw deflate (RFC 1951) decoded by hand into an output of fixed size, saying where its final
//! block ends. Any input that runs out, any code it cannot read, is a broken stream.

use super::{grow, Bits, Stop};
use crate::host::Refused;

const MAX_BITS: usize = 15;

pub const LENGTH_BASE: [u32; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
pub const LENGTH_EXTRA: [u32; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
pub const DISTANCE_BASE: [u32; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
pub const DISTANCE_EXTRA: [u32; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];
pub const CODE_LENGTH_ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];

struct Code {
    count: [i32; MAX_BITS + 1],
    symbol: Vec<u16>,
}

impl Code {
    fn new(lengths: &[u8]) -> Result<Code, Stop> {
        let mut count = [0i32; MAX_BITS + 1];
        for &l in lengths {
            count[l as usize] += 1;
        }
        let mut left = 1i32;
        for len in 1..=MAX_BITS {
            left = (left << 1) - count[len];
            if left < 0 {
                return Err(Stop::Broken);
            }
        }
        let mut offs = [0usize; MAX_BITS + 2];
        for len in 1..=MAX_BITS {
            offs[len + 1] = offs[len] + count[len] as usize;
        }
        let mut symbol = vec![0u16; lengths.len()];
        for (s, &l) in lengths.iter().enumerate() {
            if l != 0 {
                symbol[offs[l as usize]] = s as u16;
                offs[l as usize] += 1;
            }
        }
        Ok(Code { count, symbol })
    }
}

struct Walk<'a> {
    bits: Bits<'a>,
    out: Vec<u8>,
    size: usize,
}

impl Walk<'_> {
    fn take(&mut self, need: u32) -> Result<u32, Stop> {
        self.bits.take(need).map_err(|_| Stop::Broken)
    }

    fn decode(&mut self, code: &Code) -> Result<usize, Stop> {
        let (mut bits, mut first, mut index) = (0i32, 0i32, 0i32);
        for len in 1..=MAX_BITS {
            bits |= self.take(1)? as i32;
            let count = code.count[len];
            if bits - count < first {
                return Ok(code.symbol[(index + (bits - first)) as usize] as usize);
            }
            index += count;
            first = (first + count) << 1;
            bits <<= 1;
        }
        Err(Stop::Broken)
    }

    fn stored(&mut self) -> Result<(), Stop> {
        self.bits.drop_held();
        if self.bits.left() < 4 {
            return Err(Stop::Broken);
        }
        let head = self.bits.bytes(4);
        let len = head[0] as usize | (head[1] as usize) << 8;
        let nlen = head[2] as usize | (head[3] as usize) << 8;
        if len != !nlen & 0xFFFF || self.bits.left() < len || self.size - self.out.len() < len {
            return Err(Stop::Broken);
        }
        grow(&mut self.out, len)?;
        let bytes = self.bits.bytes(len);
        self.out.extend_from_slice(bytes);
        Ok(())
    }

    fn codes(&mut self, lengths: &Code, distances: &Code) -> Result<(), Stop> {
        loop {
            let symbol = self.decode(lengths)?;
            if symbol < 256 {
                if self.out.len() >= self.size {
                    return Err(Stop::Broken);
                }
                grow(&mut self.out, 1)?;
                self.out.push(symbol as u8);
                continue;
            }
            if symbol == 256 {
                return Ok(());
            }

            let symbol = symbol - 257;
            if symbol >= LENGTH_BASE.len() {
                return Err(Stop::Broken);
            }
            let len = (LENGTH_BASE[symbol] + self.take(LENGTH_EXTRA[symbol])?) as usize;

            let d = self.decode(distances)?;
            if d >= DISTANCE_BASE.len() {
                return Err(Stop::Broken);
            }
            let distance = (DISTANCE_BASE[d] + self.take(DISTANCE_EXTRA[d])?) as usize;

            if distance > self.out.len() || self.size - self.out.len() < len {
                return Err(Stop::Broken);
            }
            copy(&mut self.out, distance, len)?;
        }
    }

    fn dynamic(&mut self) -> Result<(), Stop> {
        let nlen = self.take(5)? as usize + 257;
        let ndist = self.take(5)? as usize + 1;
        let ncode = self.take(4)? as usize + 4;
        if nlen > 286 || ndist > 30 {
            return Err(Stop::Broken);
        }

        let mut lengths = [0u8; 19];
        for &at in CODE_LENGTH_ORDER.iter().take(ncode) {
            lengths[at] = self.take(3)? as u8;
        }
        let lencode = Code::new(&lengths)?;

        let mut all = [0u8; 316];
        let total = nlen + ndist;
        let mut i = 0;
        while i < total {
            let symbol = self.decode(&lencode)?;
            if symbol < 16 {
                all[i] = symbol as u8;
                i += 1;
                continue;
            }

            let (mut repeat, mut value) = (0usize, 0u8);
            if symbol == 16 {
                if i == 0 {
                    return Err(Stop::Broken);
                }
                value = all[i - 1];
                repeat = 3 + self.take(2)? as usize;
            } else if symbol == 17 {
                repeat = 3 + self.take(3)? as usize;
            } else {
                repeat += 11 + self.take(7)? as usize;
            }

            if i + repeat > total {
                return Err(Stop::Broken);
            }
            all[i..i + repeat].fill(value);
            i += repeat;
        }

        if all[256] == 0 {
            return Err(Stop::Broken);
        }

        let lit = Code::new(&all[..nlen])?;
        let dist = Code::new(&all[nlen..total])?;
        self.codes(&lit, &dist)
    }
}

pub fn copy(out: &mut Vec<u8>, distance: usize, len: usize) -> Result<(), Stop> {
    grow(out, len)?;
    let from = out.len() - distance;
    for i in 0..len {
        let b = out[from + i];
        out.push(b);
    }
    Ok(())
}

pub fn fixed_lengths() -> [u8; 288] {
    let mut lengths = [0u8; 288];
    for (s, l) in lengths.iter_mut().enumerate() {
        *l = if s < 144 { 8 } else if s < 256 { 9 } else if s < 280 { 7 } else { 8 };
    }
    lengths
}

/// The bytes written and the index just past the byte that holds the final block's last bit, or `None` for a broken stream.
pub fn into(input: &[u8], size: usize) -> Result<Option<(Vec<u8>, usize)>, Refused> {
    let mut walk = Walk { bits: Bits::new(input), out: Vec::new(), size };
    let result = (|| -> Result<(), Stop> {
        loop {
            let last = walk.take(1)?;
            match walk.take(2)? {
                0 => walk.stored()?,
                1 => {
                    let lit = Code::new(&fixed_lengths())?;
                    let dist = Code::new(&[5u8; 30])?;
                    walk.codes(&lit, &dist)?
                }
                2 => walk.dynamic()?,
                _ => return Err(Stop::Broken),
            }
            if last != 0 {
                return Ok(());
            }
        }
    })();

    match result {
        Ok(()) => Ok(Some((walk.out, walk.bits.at))),
        Err(Stop::Host(refused)) => Err(refused),
        Err(_) => Ok(None),
    }
}
