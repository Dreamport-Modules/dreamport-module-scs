//! ScsHeader.cs: a HashFS header. Both versions: "SCS#", the version, a salt, the hash method and the count of entries.
//! Version 1 then gives where its entry table starts; version 2 where its two zlib tables lie, how long each is stored,
//! how many 32-bit words the metadata table holds, and the platform.

use super::bytes::{u16, u32, u64};
use super::unpack::{NOT_SCS, OTHER_HASH, OTHER_PLATFORM, OTHER_VERSION, SALTED};
use super::Failed;
use crate::host::Container;

pub const V1_LENGTH: usize = 20;
pub const V2_LENGTH: usize = 53;

const MAGIC: u32 = 0x23534353;
const CITY: u32 = 0x59544943;
const PLATFORM_AT: usize = 52;

#[derive(Default)]
pub struct Header {
    pub version: u16,
    pub entries: i64,
    pub table_at: i64,
    pub entry_table_stored: i64,
    pub metadata_words: i64,
    pub metadata_stored: i64,
    pub entry_table_at: i64,
    pub metadata_at: i64,
}

pub fn read(file: &Container) -> Result<Header, Failed> {
    let h = file.at(0, file.len().min(V2_LENGTH as i64))?.unwrap_or_default();
    if h.len() < V1_LENGTH || u32(&h, 0) != MAGIC {
        return Err(NOT_SCS.into());
    }

    let mut header = Header { version: u16(&h, 4), entries: u32(&h, 12) as i64, ..Header::default() };
    let problem = if header.version != 1 && header.version != 2 {
        Some(OTHER_VERSION)
    } else if header.version == 2 && h.len() < V2_LENGTH {
        Some(NOT_SCS)
    } else if u32(&h, 8) != CITY {
        Some(OTHER_HASH)
    } else if u16(&h, 6) != 0 {
        Some(SALTED)
    } else if header.version == 2 && h[PLATFORM_AT] != 0 {
        Some(OTHER_PLATFORM)
    } else {
        None
    };
    if let Some(problem) = problem {
        return Err(problem.into());
    }

    if header.version == 1 {
        header.table_at = u32(&h, 16) as i64;
        return Ok(header);
    }

    header.entry_table_stored = u32(&h, 16) as i64;
    header.metadata_words = u32(&h, 20) as i64;
    header.metadata_stored = u32(&h, 24) as i64;
    header.entry_table_at = clamped(u64(&h, 28));
    header.metadata_at = clamped(u64(&h, 36));
    Ok(header)
}

pub fn clamped(offset: u64) -> i64 {
    if offset > i64::MAX as u64 {
        i64::MAX
    } else {
        offset as i64
    }
}
