use std::{collections::VecDeque, io::Read, os::fd::AsRawFd};

use crate::input::{Parser, Reader, parser::{self, Key}};

struct Streamer<R: Read + AsRawFd> {
    reader: Reader<R>,
    inputs: VecDeque<u8>,
    buf: [u8; 256],
    parser: Parser,
}

impl<R: Read + AsRawFd> Streamer<R> {
    fn new(reader: Reader<R>) -> Self {
        Self {
            reader,
            inputs: VecDeque::with_capacity(1024),
            buf: [0u8; 256],
            parser: Parser::new(),
        }
    }
}

impl<R: Read + AsRawFd> Iterator for Streamer<R> {
    type Item = parser::Key;

    fn next(&mut self) -> Option<Self::Item> {
        // if buffer is present parse and pop from front
        //    if key return
        // if fill buffer
        //    if parsing in progress
        //        poll with timeout
        //        if timeout
        //           parse with timeout
        //    poll without timeout
        //    drain to buffer

        // parse remaining inputs
        for b in &self.inputs {
            if let Some(key) = self.parser.parse(Some(*b)) {
                return Some(key);
            }
        }
        Some(Key::Esc)
    }
}
