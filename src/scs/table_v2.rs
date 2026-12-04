//! ScsTableV2.cs: version 2's tables, each one zlib stream that must decode to exactly what the header declares: 16 bytes
//! for each entry (the hash, its first metadata word, how many words describe it, the flags, folder in bit 0) and the
//! metadata's 32-bit words. Its proof covers both tables, from the first one's start to the second one's end.

use super::bytes::{u16, u32, u64};
use super::entry_bytes::MOST_EXPANSION;
use super::header::Header;
use super::tables::{self, Tables};
use super::unpack::{TABLES_BROKEN, TABLES_OUTSIDE};
use super::{records_v2, Failed};
use crate::host::{Container, Refused};
use crate::zlib::zlib;

const ENTRY_LENGTH: i64 = 16;
const WORD_LENGTH: i64 = 4;
const FOLDER_FLAG: u16 = 0x1;

const MOST_TABLE: i64 = 256 << 20;

pub fn read(file: &Container, header: &Header) -> Result<Tables, Failed> {
    let entry_table = stored(file, header.entry_table_at, header.entry_table_stored)?;
    let metadata_stored = stored(file, header.metadata_at, header.metadata_stored)?;
    let (entry_table, metadata_stored) = match (entry_table, metadata_stored) {
        (Some(e), Some(m)) => (e, m),
        _ => return Err(TABLES_OUTSIDE.into()),
    };

    let table = decoded(&entry_table, header.entries * ENTRY_LENGTH)?;
    let metadata = decoded(&metadata_stored, header.metadata_words * WORD_LENGTH)?;
    let (table, metadata) = match (table, metadata) {
        (Some(t), Some(m)) => (t, m),
        _ => return Err(TABLES_BROKEN.into()),
    };

    let mut entries = tables::entries(header.entries)?;
    for at in (0..table.len()).step_by(ENTRY_LENGTH as usize) {
        let entry = records_v2::entry(
            u64(&table, at),
            &metadata,
            u32(&table, at + 8),
            u16(&table, at + 12) as i64,
            u16(&table, at + 14) & FOLDER_FLAG != 0,
        )?;
        tables::add(&mut entries, entry)?;
    }

    let from = header.entry_table_at.min(header.metadata_at);
    let to = (header.entry_table_at + header.entry_table_stored).max(header.metadata_at + header.metadata_stored);
    tables::made(entries, false, from, to - from)
}

fn stored(file: &Container, at: i64, length: i64) -> Result<Option<Vec<u8>>, Refused> {
    if length > i32::MAX as i64 {
        return Ok(None);
    }
    file.at(at, length)
}

fn decoded(stored: &[u8], size: i64) -> Result<Option<Vec<u8>>, Refused> {
    if size > MOST_TABLE || size > stored.len() as i64 * MOST_EXPANSION {
        return Ok(None);
    }
    zlib::into(stored, size as usize)
}
