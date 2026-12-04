use crate::input::{parser, reader};

struct Streamer {
    reader: reader::Reader<std::io::Stdin>,
}

impl Iterator for Streamer {
    type Item = parser::Key;

    fn next(&mut self) -> Option<Self::Item> {
        Some(parser::Key::RightArrow)
    }
}
