//! ScsLocate.cs: index mode, each file located, never decoded. A compressed file is one zlib block the host's decoder
//! reads back. The archive's proof covers its tables.

use super::entry::Entry;
use super::entry_bytes;
use super::tables::Tables;

const AS_IT_LIES: i32 = 0;
const COMPRESSED: i32 = 1;
pub const STORED: &str = "stored";
pub const ZLIB: &str = "zlib";

/// DreamportRange's fields, as a reader declares them.
pub struct Range {
    pub offset: i64,
    pub length: i64,
    pub method: i32,
    pub size: i64,
    pub decoder: &'static str,
    pub block_size: i32,
    pub blocks: Vec<i32>,
}

pub fn proven(tables: &Tables) -> (i64, i64) {
    (tables.proof_at, tables.proof_length)
}

/// One file's range, or the problem the C# reader refuses it with when it is selected.
pub fn one(container_len: i64, entry: &Entry) -> Result<Range, &'static str> {
    match entry_bytes::check(container_len, entry, false) {
        Some(problem) => Err(problem),
        None => Ok(take(entry)),
    }
}

fn take(entry: &Entry) -> Range {
    if !entry.zlib || entry.size == 0 {
        Range { offset: entry.offset, length: entry.size, method: AS_IT_LIES, size: entry.size, decoder: STORED, block_size: 0, blocks: Vec::new() }
    } else {
        Range {
            offset: entry.offset,
            length: entry.stored,
            method: COMPRESSED,
            size: entry.size,
            decoder: ZLIB,
            block_size: entry.size as i32,
            blocks: vec![entry.stored as i32],
        }
    }
}
