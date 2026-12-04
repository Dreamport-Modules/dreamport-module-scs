//! ScsTableV1.cs: version 1's entry table, 32 bytes each: the hash, the offset, the flags (folder, zlib, encrypted), a
//! checksum this reader does not hold anything to, the size and the stored size. Its proof is the table itself.

use super::bytes::{u32, u64};
use super::entry::{Entry, Form};
use super::header::{clamped, Header};
use super::tables::{self, Tables};
use super::unpack::TABLES_OUTSIDE;
use super::Failed;
use crate::host::Container;

const ENTRY_LENGTH: i64 = 32;
const FOLDER_FLAG: u32 = 0x1;
const ZLIB_FLAG: u32 = 0x2;
const ENCRYPTED_FLAG: u32 = 0x8;

pub fn read(file: &Container, header: &Header) -> Result<Tables, Failed> {
    let length = header.entries * ENTRY_LENGTH;
    let table = if length > i32::MAX as i64 { None } else { file.at(header.table_at, length)? };
    let table = table.ok_or(TABLES_OUTSIDE)?;

    let mut entries = tables::entries(header.entries)?;
    for at in (0..table.len()).step_by(ENTRY_LENGTH as usize) {
        let flags = u32(&table, at + 16);
        let mut entry = Entry::new(u64(&table, at), if flags & FOLDER_FLAG != 0 { Form::Folder } else { Form::File });
        entry.offset = clamped(u64(&table, at + 8));
        entry.zlib = flags & ZLIB_FLAG != 0;
        entry.encrypted = flags & ENCRYPTED_FLAG != 0;
        entry.size = u32(&table, at + 24) as i64;
        entry.stored = u32(&table, at + 28) as i64;
        tables::add(&mut entries, entry)?;
    }

    tables::made(entries, true, header.table_at, length)
}
