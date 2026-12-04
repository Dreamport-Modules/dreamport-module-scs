//! The reader `scs`: every file of one HashFS archive (versions 1 and 2) that its folder listings name, and where its
//! bytes lie. A translation of Somnium's C# reader (`Unpackers/Scs/*.cs`), one Rust file per C# file; selection stays
//! in the host, and the host decodes what is compressed.

pub mod bytes;
pub mod city_hash;
pub mod entry;
pub mod entry_bytes;
pub mod folder_names;
pub mod header;
pub mod locate;
pub mod records_v2;
pub mod table_v1;
pub mod table_v2;
pub mod tables;
pub mod tree;
pub mod unpack;

use crate::host::Refused;

/// A C# problem string, or a read the host refused, which ends the whole listing.
pub enum Failed {
    Problem(&'static str),
    Host(Refused),
}

impl From<&'static str> for Failed {
    fn from(problem: &'static str) -> Failed {
        Failed::Problem(problem)
    }
}

impl From<Refused> for Failed {
    fn from(refused: Refused) -> Failed {
        Failed::Host(refused)
    }
}
