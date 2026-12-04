//! DreamportInflate.cs: raw deflate (RFC 1951) into an output of fixed size, as .NET's DeflateStream (zlib) reads it.
//! zlib refuses an incomplete set of codes (but for a lone code of one bit), and a stream that would write more than the
//! output holds is refused. A stream whose input runs out is not refused: it gives what it decoded so far.

use super::inflate_walk::{copy, fixed_lengths, CODE_LENGTH_ORDER, DISTANCE_BASE, DISTANCE_EXTRA, LENGTH_BASE, LENGTH_EXTRA};
use super::{grow, Bits, Stop};
use crate::host::Refused;

const MAX_BITS: usize = 15;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Codes,
    Lens,
    Dists,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    Complete,
    Single,
    Empty,
}

struct Code {
    kind: Kind,
    shape: Shape,
    count: [i32; MAX_BITS + 1],
    symbol: Vec<u16>,
}

impl Code {
    fn new(lengths: &[u8], kind: Kind) -> Result<Code, Stop> {
        let mut count = [0i32; MAX_BITS + 1];
        for &l in lengths {
            count[l as usize] += 1;
        }
        let max = (1..=MAX_BITS).rev().find(|&l| count[l] != 0).unwrap_or(0);
        let mut code = Code { kind, shape: Shape::Complete, count, symbol: vec![0u16; lengths.len()] };
        if max == 0 {
            code.shape = Shape::Empty;
            return Ok(code);
        }

        let mut left = 1i32;
        for len in 1..=MAX_BITS {
            left = (left << 1) - count[len];
            if left < 0 {
                return Err(Stop::Broken);
            }
        }
        if left > 0 {
            if kind == Kind::Codes || max != 1 {
                return Err(Stop::Broken);
            }
            code.shape = Shape::Single;
        }

        let mut offs = [0usize; MAX_BITS + 2];
        for len in 1..=MAX_BITS {
            offs[len + 1] = offs[len] + count[len] as usize;
        }
        for (s, &l) in lengths.iter().enumerate() {
            if l != 0 {
                code.symbol[offs[l as usize]] = s as u16;
                offs[l as usize] += 1;
            }
        }
        Ok(code)
    }
}

struct Inflate<'a> {
    bits: Bits<'a>,
    out: Vec<u8>,
    size: usize,
}

impl Inflate<'_> {
    fn decode(&mut self, code: &Code) -> Result<usize, Stop> {
        match code.shape {
            Shape::Empty => {
                self.bits.take(1)?;
                return if code.kind == Kind::Codes { Ok(0) } else { Err(Stop::Broken) };
            }
            Shape::Single => {
                return if self.bits.take(1)? == 0 { Ok(code.symbol[0] as usize) } else { Err(Stop::Broken) };
            }
            Shape::Complete => {}
        }
        let (mut bits, mut first, mut index) = (0i32, 0i32, 0i32);
        for len in 1..=MAX_BITS {
            bits |= self.bits.take(1)? as i32;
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
        let len = self.bits.take(16)? as usize;
        let nlen = self.bits.take(16)? as usize;
        if len != !nlen & 0xFFFF {
            return Err(Stop::Broken);
        }
        let n = len.min(self.bits.left());
        if n > self.size - self.out.len() {
            return Err(Stop::Broken);
        }
        grow(&mut self.out, n)?;
        let bytes = self.bits.bytes(n);
        self.out.extend_from_slice(bytes);
        if n < len {
            return Err(Stop::Short);
        }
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
            let len = (LENGTH_BASE[symbol] + self.bits.take(LENGTH_EXTRA[symbol])?) as usize;

            let d = self.decode(distances)?;
            if d >= DISTANCE_BASE.len() {
                return Err(Stop::Broken);
            }
            let distance = (DISTANCE_BASE[d] + self.bits.take(DISTANCE_EXTRA[d])?) as usize;

            if distance > self.out.len() || self.size - self.out.len() < len {
                return Err(Stop::Broken);
            }
            copy(&mut self.out, distance, len)?;
        }
    }

    fn dynamic(&mut self) -> Result<(), Stop> {
        let nlen = self.bits.take(5)? as usize + 257;
        let ndist = self.bits.take(5)? as usize + 1;
        let ncode = self.bits.take(4)? as usize + 4;
        if nlen > 286 || ndist > 30 {
            return Err(Stop::Broken);
        }

        let mut lengths = [0u8; 19];
        for &at in CODE_LENGTH_ORDER.iter().take(ncode) {
            lengths[at] = self.bits.take(3)? as u8;
        }
        let lencode = Code::new(&lengths, Kind::Codes)?;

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

            let (repeat, value) = if symbol == 16 {
                let extra = self.bits.take(2)? as usize;
                if i == 0 {
                    return Err(Stop::Broken);
                }
                (3 + extra, all[i - 1])
            } else if symbol == 17 {
                (3 + self.bits.take(3)? as usize, 0)
            } else {
                (11 + self.bits.take(7)? as usize, 0)
            };

            if i + repeat > total {
                return Err(Stop::Broken);
            }
            all[i..i + repeat].fill(value);
            i += repeat;
        }

        if all[256] == 0 {
            return Err(Stop::Broken);
        }

        let lit = Code::new(&all[..nlen], Kind::Lens)?;
        let dist = Code::new(&all[nlen..total], Kind::Dists)?;
        self.codes(&lit, &dist)
    }
}

/// What the stream decodes to, at most `size` bytes, or `None` when zlib would refuse it.
pub fn into(input: &[u8], size: usize) -> Result<Option<Vec<u8>>, Refused> {
    let mut inflate = Inflate { bits: Bits::new(input), out: Vec::new(), size };
    let result = (|| -> Result<(), Stop> {
        loop {
            let last = inflate.bits.take(1)?;
            match inflate.bits.take(2)? {
                0 => inflate.stored()?,
                1 => {
                    let lit = Code::new(&fixed_lengths(), Kind::Lens)?;
                    let dist = Code::new(&[5u8; 32], Kind::Dists)?;
                    inflate.codes(&lit, &dist)?
                }
                2 => inflate.dynamic()?,
                _ => return Err(Stop::Broken),
            }
            if last != 0 {
                return Ok(());
            }
        }
    })();

    match result {
        Ok(()) | Err(Stop::Short) => Ok(Some(inflate.out)),
        Err(Stop::Host(refused)) => Err(refused),
        Err(Stop::Broken) => Ok(None),
    }
}
