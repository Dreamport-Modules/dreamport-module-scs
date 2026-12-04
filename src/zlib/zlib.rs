//! DreamportZlib.cs: one zlib stream (RFC 1950), its two-byte header, raw deflate, and the Adler-32 of what it decodes to
//! at its very end. A stream that carries no Adler-32 at all is read only when its deflate data ends at its very last
//! byte. `Some` only when it decodes to exactly `size` bytes, as the reader asks.

use super::{inflate, inflate_walk};
use crate::host::Refused;

const HEADER: usize = 2;
const TRAILER: usize = 4;

pub fn into(input: &[u8], size: usize) -> Result<Option<Vec<u8>>, Refused> {
    if input.len() <= HEADER || !header_is_zlib(input[0], input[1]) {
        return Ok(None);
    }

    if input.len() >= HEADER + TRAILER {
        if let Some(out) = inflate::into(&input[HEADER..input.len() - TRAILER], size)? {
            if adler32(&out) == stored(input) {
                return Ok(if out.len() == size { Some(out) } else { None });
            }
        }
    }

    Ok(match inflate_walk::into(&input[HEADER..], size)? {
        Some((out, end)) if end == input.len() - HEADER && out.len() == size => Some(out),
        _ => None,
    })
}

fn header_is_zlib(cmf: u8, flg: u8) -> bool {
    cmf & 0x0F == 8 && cmf >> 4 <= 7 && flg & 0x20 == 0 && ((cmf as u32) << 8 | flg as u32) % 31 == 0
}

fn stored(input: &[u8]) -> u32 {
    let at = input.len() - TRAILER;
    u32::from_be_bytes([input[at], input[at + 1], input[at + 2], input[at + 3]])
}

fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65521;
    let (mut a, mut b) = (1u32, 0u32);
    for chunk in data.chunks(5552) {
        for &d in chunk {
            a += d as u32;
            b += a;
        }
        a %= MOD;
        b %= MOD;
    }
    b << 16 | a
}
