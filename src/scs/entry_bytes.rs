//! ScsEntryBytes.cs: an entry's sizes held before anything is read, then its bytes: as they lie, or one zlib stream
//! decoded into exactly the size it declares. Decoded here (a folder's listing), a size is held to one read and to what
//! its stored bytes could hold; located in place, the host holds it when the entry is read.

use super::entry::Entry;
use super::unpack::{ENCRYPTED, EXPANDS, OUTSIDE, SIZES_DIFFER, TOO_LARGE_COMPRESSED, TOO_LARGE_STORED, UNDECODED};
use crate::host::{Container, Refused};
use crate::zlib::zlib;

pub const MOST_EXPANSION: i64 = 1032;
pub const MOST_DECODED: i64 = 64 << 20;

pub fn check(container_len: i64, entry: &Entry, decodes_here: bool) -> Option<&'static str> {
    if entry.encrypted {
        return Some(ENCRYPTED);
    }
    if entry.offset > container_len - entry.stored {
        return Some(OUTSIDE);
    }

    if !entry.zlib {
        if entry.stored != entry.size {
            return Some(SIZES_DIFFER);
        }
        return if decodes_here && entry.size > i32::MAX as i64 { Some(TOO_LARGE_STORED) } else { None };
    }

    if entry.size > i32::MAX as i64 {
        return Some(TOO_LARGE_COMPRESSED);
    }
    if entry.size > 0 && entry.stored == 0 {
        return Some(EXPANDS);
    }
    if !decodes_here {
        return if entry.size > 0 && entry.stored > i32::MAX as i64 { Some(TOO_LARGE_STORED) } else { None };
    }
    if entry.size > MOST_DECODED {
        return Some(TOO_LARGE_COMPRESSED);
    }
    if entry.size > entry.stored * MOST_EXPANSION {
        return Some(EXPANDS);
    }
    None
}

pub fn read(file: &Container, entry: &Entry) -> Result<Result<Vec<u8>, &'static str>, Refused> {
    if let Some(problem) = check(file.len(), entry, true) {
        return Ok(Err(problem));
    }
    if entry.size == 0 {
        return Ok(Ok(Vec::new()));
    }

    let stored = if entry.stored > i32::MAX as i64 { None } else { file.at(entry.offset, entry.stored)? };
    let stored = match stored {
        Some(stored) => stored,
        None => return Ok(Err(OUTSIDE)),
    };
    if !entry.zlib {
        return Ok(Ok(stored));
    }

    Ok(zlib::into(&stored, entry.size as usize)?.ok_or(UNDECODED))
}
