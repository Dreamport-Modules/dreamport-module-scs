//! ScsRecordsV2.cs: the metadata words that describe one version 2 entry. Each word holds a kind in its top byte and,
//! below it, where that kind's body starts. A plain file (0x80) and a folder (0x81) have a 16-byte body: the stored
//! length in 28 bits and the compression in the top 4 (0 stored, 1 zlib), the size, a word every archive measured leaves
//! 0, and the offset in units of 16 bytes. An image (1), a mip proxy (3) or mip (0x82, 0x83, 0x84) is a packed
//! texture's. Other kinds sit beside a plain record and describe it; they are not part of its bytes.

use super::bytes::u32;
use super::entry::{Entry, Form};
use super::unpack::{FOLDER_MISMATCH, TABLES_BROKEN, UNKNOWN_RECORD};

const PLAIN: u32 = 0x80;
const FOLDER_RECORD: u32 = 0x81;
const BODY_WORDS: i64 = 4;
const ZLIB: u32 = 1;
const OFFSET_UNIT: i64 = 16;

pub fn entry(hash: u64, metadata: &[u8], first: u32, count: i64, flagged_folder: bool) -> Result<Entry, &'static str> {
    let words = (metadata.len() / 4) as i64;
    let first = first as i64;
    if first + count > words {
        return Err(TABLES_BROKEN);
    }

    let mut described = 0u32;
    let mut body = -1i64;
    let mut packed = false;
    for w in first..first + count {
        let word = u32(metadata, (w * 4) as usize);
        let kind = word >> 24;
        let at = (word & 0xFFFFFF) as i64;
        if at >= words {
            return Err(TABLES_BROKEN);
        } else if texture(kind) {
            packed = true;
        } else if kind != PLAIN && kind != FOLDER_RECORD {
            continue;
        } else if described != 0 {
            return Err(UNKNOWN_RECORD);
        } else if at + BODY_WORDS > words {
            return Err(TABLES_BROKEN);
        } else {
            described = kind;
            body = at;
        }
    }

    let mut entry = Entry::new(hash, if packed { Form::Packed } else { Form::File });
    if (described == FOLDER_RECORD) != flagged_folder || (described == FOLDER_RECORD && packed) {
        return Err(FOLDER_MISMATCH);
    }
    if described == 0 && !packed {
        return Err(UNKNOWN_RECORD);
    }
    if described != 0 && !packed {
        described_by(&mut entry, metadata, (body * 4) as usize, described == FOLDER_RECORD)?;
    }
    Ok(entry)
}

fn described_by(entry: &mut Entry, metadata: &[u8], at: usize, folder: bool) -> Result<(), &'static str> {
    let stored = u32(metadata, at);
    let size = u32(metadata, at + 4);
    if u32(metadata, at + 8) != 0 {
        return Err(UNKNOWN_RECORD);
    }

    let codec = stored >> 28;
    entry.form = if folder { Form::Folder } else { Form::File };
    entry.stored = (stored & 0x0FFFFFFF) as i64;
    entry.size = size as i64;
    entry.offset = u32(metadata, at + 12) as i64 * OFFSET_UNIT;
    entry.zlib = codec == ZLIB;

    if codec > ZLIB {
        if folder {
            return Err(UNKNOWN_RECORD);
        }
        entry.form = Form::Packed;
    }
    Ok(())
}

fn texture(kind: u32) -> bool {
    kind == 0x01 || kind == 0x03 || kind == 0x82 || kind == 0x83 || kind == 0x84
}
