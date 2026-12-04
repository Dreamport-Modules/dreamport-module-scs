//! ScsEntry.cs and ScsForm.cs: one entry of a HashFS table, what it is, and where its bytes lie.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    File,
    Folder,
    Packed,
}

#[derive(Clone, Copy, Debug)]
pub struct Entry {
    pub hash: u64,
    pub form: Form,
    pub offset: i64,
    pub stored: i64,
    pub size: i64,
    pub zlib: bool,
    pub encrypted: bool,
}

impl Entry {
    pub fn new(hash: u64, form: Form) -> Entry {
        Entry { hash, form, offset: 0, stored: 0, size: 0, zlib: false, encrypted: false }
    }
}
