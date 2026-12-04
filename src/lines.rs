//! The ABI v4 listing: UTF-8 JSON Lines, the container first, then one line per file the folder listings name, in the
//! order the C# reader walks them. A packed texture, or a file in a codec the reader does not decode, is left out, as the
//! C# reader leaves it out in both modes.

use crate::host::{Container, Refused, TOO_LARGE};
use crate::scs::entry::Form;
use crate::scs::locate::{self, Range};
use crate::scs::{tables, tree, unpack, Failed};
use std::fmt::Write;

pub fn list_scs(file: &Container) -> Result<Vec<u8>, Refused> {
    let (tables, files) = match tables::read(file).and_then(|t| tree::walk(file, &t).map(|f| (t, f))) {
        Ok(read) => read,
        Err(Failed::Problem(problem)) => return Err(Refused(unpack::refusal(problem))),
        Err(Failed::Host(refused)) => return Err(refused),
    };

    let mut lines = Lines::default();
    let (index_at, index_length) = locate::proven(&tables);
    let mut line = String::new();
    let _ = write!(line, "{{\"archive\":{{\"indexAt\":{},\"indexLength\":{},\"mount\":\"\"}}}}", index_at, index_length);
    lines.add(&line)?;

    for named in files.iter().filter(|n| n.entry.form != Form::Packed) {
        line.clear();
        line.push_str("{\"path\":");
        quote(&mut line, &named.path);
        match locate::one(file.len(), &named.entry) {
            Ok(range) => entry(&mut line, &range),
            Err(problem) => {
                line.push_str(",\"problem\":");
                quote(&mut line, problem);
            }
        }
        line.push('}');
        lines.add(&line)?;
    }

    Ok(lines.out)
}

fn entry(line: &mut String, r: &Range) {
    let _ = write!(
        line,
        ",\"offset\":{},\"length\":{},\"method\":{},\"size\":{},\"decoder\":\"{}\",\"blockSize\":{},\"blocks\":[",
        r.offset, r.length, r.method, r.size, r.decoder, r.block_size
    );
    for (i, b) in r.blocks.iter().enumerate() {
        if i > 0 {
            line.push(',');
        }
        let _ = write!(line, "{}", b);
    }
    line.push(']');
}

fn quote(line: &mut String, text: &str) {
    line.push('"');
    for c in text.chars() {
        match c {
            '"' => line.push_str("\\\""),
            '\\' => line.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(line, "\\u{:04x}", c as u32);
            }
            c => line.push(c),
        }
    }
    line.push('"');
}

#[derive(Default)]
struct Lines {
    out: Vec<u8>,
}

impl Lines {
    fn add(&mut self, line: &str) -> Result<(), Refused> {
        self.out.try_reserve(line.len() + 1).map_err(|_| Refused(TOO_LARGE))?;
        self.out.extend_from_slice(line.as_bytes());
        self.out.push(b'\n');
        Ok(())
    }
}
