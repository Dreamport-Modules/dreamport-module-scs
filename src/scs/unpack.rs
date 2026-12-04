//! ScsUnpack.cs: the problems a listing shares with the reader, word for word.

pub const NOT_SCS: &str = "it is not a HashFS archive: it does not start with an SCS# header";
pub const OTHER_VERSION: &str = "it is a HashFS version this reader does not open; it opens 1 and 2";
pub const OTHER_HASH: &str = "it addresses its files by a hash other than CityHash64, which this reader does not read";
pub const SALTED: &str = "it salts the hash of its paths, which this reader does not read";
pub const OTHER_PLATFORM: &str = "it was written for a platform other than the PC, which this reader does not open";
pub const TABLES_OUTSIDE: &str = "its tables do not fit inside it";
pub const TABLES_BROKEN: &str = "its tables do not decode to what its header declares";
pub const TWO_ENTRIES: &str = "two of its entries have the same hash";
pub const FOLDER_MISMATCH: &str = "an entry is marked a folder and described as a file, or the other way";
pub const UNKNOWN_RECORD: &str = "it describes an entry in a way this reader does not understand";

pub const BAD_LISTING: &str = "a folder's listing does not hold what its count of names says";
pub const UNREADABLE_NAME: &str = "a folder lists a name that is not UTF-8 text";
pub const LISTED_ABSENT: &str = "a folder lists a name the archive does not hold";
pub const LISTED_TWICE: &str = "two listings, or one listing twice, name the same entry";
pub const LISTED_OTHERWISE: &str = "a folder lists a file as a folder, or a folder as a file";

pub const OUTSIDE: &str = "a file's bytes do not lie inside the archive";
pub const ENCRYPTED: &str = "a file is encrypted, which this reader does not read";
pub const SIZES_DIFFER: &str = "a file kept as it is declares two different sizes";
pub const TOO_LARGE_STORED: &str = "a file is larger than 2 GiB, more than this reader copies at once";
pub const TOO_LARGE_COMPRESSED: &str = "a compressed file declares more than 64 MiB, more than this reader decodes at once";
pub const EXPANDS: &str = "a compressed file declares more bytes than its compressed bytes could hold";
pub const UNDECODED: &str = "a file does not decode to the size it declares";

/// What `dp_list` returns for an archive it cannot list: -2 for what this reader does not open, -1 for the rest.
pub fn refusal(problem: &str) -> i64 {
    if [OTHER_VERSION, OTHER_HASH, SALTED, OTHER_PLATFORM, ENCRYPTED].contains(&problem) {
        -2
    } else {
        -1
    }
}
