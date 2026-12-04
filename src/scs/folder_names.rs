//! ScsFolderNames.cs and ScsListed.cs: the names one folder's listing holds, each with whether it is a folder. Version 1:
//! text lines, '*' before a folder, one final line break allowed. Version 2: a 32-bit count, one length byte for each
//! name, then the names, '/' before a folder; the listing ends where its last name does.

use super::bytes::u32;
use super::unpack::BAD_LISTING;

pub struct Listed<'a> {
    pub name: &'a [u8],
    pub folder: bool,
}

pub fn read(listing: &[u8], text: bool) -> Result<Vec<Listed<'_>>, &'static str> {
    if text {
        Ok(lines(listing))
    } else {
        counted(listing).ok_or(BAD_LISTING)
    }
}

fn lines(listing: &[u8]) -> Vec<Listed<'_>> {
    let mut names = Vec::new();
    let mut start = 0;
    for i in 0..=listing.len() {
        if i < listing.len() && listing[i] != b'\n' {
            continue;
        }
        if i == listing.len() && start == i {
            break;
        }
        names.push(named(listing, start, i - start, b'*'));
        start = i + 1;
    }
    names
}

fn counted(listing: &[u8]) -> Option<Vec<Listed<'_>>> {
    if listing.len() < 4 {
        return None;
    }
    let count = u32(listing, 0) as usize;
    if count > listing.len() - 4 {
        return None;
    }

    let mut names = Vec::with_capacity(count);
    let mut at = 4 + count;
    for i in 0..count {
        let length = listing[4 + i] as usize;
        if length > listing.len() - at {
            return None;
        }
        names.push(named(listing, at, length, b'/'));
        at += length;
    }

    if at != listing.len() {
        return None;
    }
    Some(names)
}

fn named(listing: &[u8], at: usize, length: usize, folder_mark: u8) -> Listed<'_> {
    let folder = length > 0 && listing[at] == folder_mark;
    let skip = folder as usize;
    Listed { name: &listing[at + skip..at + length], folder }
}
