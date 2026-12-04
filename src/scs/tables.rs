//! ScsTables.cs: every entry of one archive by the hash of its path, how its folders list their names, and the region
//! its proof covers. The entries are kept sorted by hash rather than in a dictionary; a hash taken twice is refused.

use super::entry::Entry;
use super::header::{self, Header};
use super::unpack::TWO_ENTRIES;
use super::{table_v1, table_v2, Failed};
use crate::host::{Container, Refused, TOO_LARGE};

pub struct Tables {
    pub entries: Vec<Entry>,
    pub text_listings: bool,
    pub proof_at: i64,
    pub proof_length: i64,
}

impl Tables {
    pub fn find(&self, hash: u64) -> Option<usize> {
        self.entries.binary_search_by_key(&hash, |e| e.hash).ok()
    }
}

pub fn read(file: &Container) -> Result<Tables, Failed> {
    let header: Header = header::read(file)?;
    if header.version == 1 {
        table_v1::read(file, &header)
    } else {
        table_v2::read(file, &header)
    }
}

pub fn entries(count: i64) -> Result<Vec<Entry>, Refused> {
    let mut entries = Vec::new();
    entries.try_reserve_exact(count.clamp(0, 1 << 20) as usize).map_err(|_| Refused(TOO_LARGE))?;
    Ok(entries)
}

pub fn add(entries: &mut Vec<Entry>, entry: Entry) -> Result<(), Failed> {
    entries.try_reserve(1).map_err(|_| Refused(TOO_LARGE))?;
    entries.push(entry);
    Ok(())
}

pub fn made(mut entries: Vec<Entry>, text_listings: bool, proof_at: i64, proof_length: i64) -> Result<Tables, Failed> {
    entries.sort_unstable_by_key(|e| e.hash);
    if entries.windows(2).any(|w| w[0].hash == w[1].hash) {
        return Err(TWO_ENTRIES.into());
    }
    Ok(Tables { entries, text_listings, proof_at, proof_length })
}
