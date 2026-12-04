//! ScsTree.cs and ScsNamed.cs: every file an archive's folder listings name, walked from the root folder (the hash of
//! ""). A path is its folder's path, '/', and the listed name. A name the archive does not hold, one reached twice, or one
//! listed as the other kind is refused; an entry no listing reaches cannot be named, and is left out.

use super::city_hash;
use super::entry::{Entry, Form};
use super::tables::Tables;
use super::unpack::{LISTED_ABSENT, LISTED_OTHERWISE, LISTED_TWICE, UNREADABLE_NAME};
use super::{entry_bytes, folder_names, Failed};
use crate::host::{Container, Refused, TOO_LARGE};

pub struct Named {
    pub path: String,
    pub entry: Entry,
}

struct Walk<'a> {
    file: &'a Container,
    tables: &'a Tables,
    reached: Vec<bool>,
    files: Vec<Named>,
}

pub fn walk(file: &Container, tables: &Tables) -> Result<Vec<Named>, Failed> {
    let mut walk = Walk { file, tables, reached: vec![false; tables.entries.len()], files: Vec::new() };
    let mut folders: Vec<String> = Vec::new();
    if tables.find(city_hash::of(b"")).is_some() {
        folders.push(String::new());
    }

    while let Some(path) = folders.pop() {
        walk.folder(&path, &mut folders)?;
    }
    Ok(walk.files)
}

impl Walk<'_> {
    fn folder(&mut self, path: &str, folders: &mut Vec<String>) -> Result<(), Failed> {
        let entry = self.reached(path, Form::Folder)?;
        let listing = entry_bytes::read(self.file, &entry)?.map_err(Failed::Problem)?;
        let names = folder_names::read(&listing, self.tables.text_listings)?;

        for listed in names {
            let name = std::str::from_utf8(listed.name).map_err(|_| UNREADABLE_NAME)?;
            let mut child = String::new();
            child.try_reserve(path.len() + 1 + name.len()).map_err(|_| Refused(TOO_LARGE))?;
            if !path.is_empty() {
                child.push_str(path);
                child.push('/');
            }
            child.push_str(name);

            if listed.folder {
                folders.try_reserve(1).map_err(|_| Refused(TOO_LARGE))?;
                folders.push(child);
                continue;
            }

            let file = self.reached(&child, Form::File)?;
            self.files.try_reserve(1).map_err(|_| Refused(TOO_LARGE))?;
            self.files.push(Named { path: child, entry: file });
        }
        Ok(())
    }

    fn reached(&mut self, path: &str, listed_as: Form) -> Result<Entry, Failed> {
        let at = self.tables.find(city_hash::of(path.as_bytes())).ok_or(LISTED_ABSENT)?;
        let entry = self.tables.entries[at];
        if (entry.form == Form::Folder) != (listed_as == Form::Folder) {
            return Err(LISTED_OTHERWISE.into());
        }
        if self.reached[at] {
            return Err(LISTED_TWICE.into());
        }
        self.reached[at] = true;
        Ok(entry)
    }
}
