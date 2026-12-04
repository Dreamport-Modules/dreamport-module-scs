//! The contract's zlib (`contract/Decode`), which the reader needs for version 2's tables and for compressed folder
//! listings: `DreamportZlib.cs`, `DreamportInflate.cs` (raw deflate as .NET's DeflateStream reads it) and
//! `DreamportInflateWalk.cs`, one Rust file each.

pub mod inflate;
pub mod inflate_walk;
pub mod zlib;

use crate::host::Refused;

pub enum Stop {
    /// The input ended before the stream did.
    Short,
    Broken,
    Host(Refused),
}

pub struct Bits<'a> {
    input: &'a [u8],
    pub at: usize,
    hold: u64,
    count: u32,
}

impl<'a> Bits<'a> {
    pub fn new(input: &'a [u8]) -> Bits<'a> {
        Bits { input, at: 0, hold: 0, count: 0 }
    }

    /// `need` bits, least significant first, pulling whole bytes only while fewer are held.
    pub fn take(&mut self, need: u32) -> Result<u32, Stop> {
        while self.count < need {
            if self.at >= self.input.len() {
                return Err(Stop::Short);
            }
            self.hold |= (self.input[self.at] as u64) << self.count;
            self.at += 1;
            self.count += 8;
        }
        let value = (self.hold & ((1u64 << need) - 1)) as u32;
        self.hold >>= need;
        self.count -= need;
        Ok(value)
    }

    pub fn drop_held(&mut self) {
        self.hold = 0;
        self.count = 0;
    }

    pub fn left(&self) -> usize {
        self.input.len() - self.at
    }

    pub fn bytes(&mut self, n: usize) -> &'a [u8] {
        let from = self.at;
        self.at += n;
        &self.input[from..from + n]
    }
}

pub fn grow(out: &mut Vec<u8>, more: usize) -> Result<(), Stop> {
    out.try_reserve(more).map_err(|_| Stop::Host(Refused(crate::host::TOO_LARGE)))
}
