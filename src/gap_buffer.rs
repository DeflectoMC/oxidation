use std::{
    io::{BufWriter, Write, stdout},
    iter::{Chain, Copied},
    slice::Iter,
};

/**
 * GapBuffer is a dynamically growing array with a gap in the middle. It's commonly
 * used as the underlying data structure for buffering user inputs efficiently. Ropes
 * are another common data structure, and is more efficient than gap buffers, but is
 * also more complicated to implement.
 *
 * GapBuffer takes advantage of a couple key observations.
 *
 * 1. Inserts to the end of an array is cheap and takes constant time.
 * 2. Inserts to the front is expensive as it requires all pre-occupied
 *    slots to shift to the right. Cost is linear to the len of the array.
 * 3. Edits to a file are typically clustered in the same area.
 *
 * When inserts are made in-between occupied slots, instead of having to shift
 * elements to the right for every insert, it performs one large shift creating
 * a gap of unoccupied slots allowing constant time inserts.
 *
 * example: insert a b c starting at index 4 into range 0 - 9 with array sized 15
 *
 * unoccupied slots represented as *
 * starting array [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, *, *, *, *, *]
 *
 * 1. shift entire left starting at 4 [0, 1, 2, 3, 4, *, *, *, *, *, 5, 6, 7, 8, 9]
 * 2. insert a, b, c in constant time [0, 1, 2, 3, 4, a, b, c, *, *, 5, 6, 7, 8, 9]
 *
 * Without gap buffers, this operation would have taken 3x shifts.
 *
 * TODO: Add invariant checks
 * 1. num inserted + gap == capacity
 * 2. gap start < gap end
 * 3. gap end <= capacity
 * 4. gap start >= 0
 */
pub struct GapBuffer {
    buf: Vec<char>,
    start: usize,
    end: usize,
}

impl<'a> IntoIterator for &'a GapBuffer {
    type Item = char;
    // Copied dereferences the chars
    type IntoIter = Copied<Chain<Iter<'a, char>, Iter<'a, char>>>;

    // Chains the left half and right half of the buffer
    fn into_iter(self) -> Self::IntoIter {
        self.buf[..self.start]
            .iter()
            .chain(&self.buf[self.end..])
            .copied()
    }
}

impl GapBuffer {
    pub fn with_capacity(n: usize) -> Self {
        let buf = vec![' '; n];
        let end = buf.capacity();
        GapBuffer { buf, start: 0, end }
    }

    pub fn insert(&mut self, cursor_pos: usize, c: char) {
        if self.gap_filled() {
            self.resize(self.buf.capacity() * 2);
        }

        if cursor_pos > self.start {
            // 1 2 3 4 5 6 | 7 8
            //         s           e   c
            // 1 2 3 4 |           | 5 6 7 8
            //             s,c         e
            // 1 2 3 4 5 6 |           | 7 8
            let delta = cursor_pos - self.start;
            self.buf.copy_within(self.end..self.end + delta, self.start);
            self.start += delta;
            self.end = std::cmp::min(self.end + delta, self.buf.capacity() - 1);
        } else if cursor_pos < self.start {
            // 1 2 | 3 4 5 6 7 8
            //   c     s           e
            // 1 2 3 4 |           | 5 6 7 8
            //     s,c         e
            // 1 2 |           | 7 8
            let delta = self.start - cursor_pos;
            self.buf
                .copy_within(cursor_pos..self.start, self.end - delta);
            self.start = cursor_pos;
            self.end -= delta;
        }

        self.buf[self.start] = c;
        self.start += 1;
    }

    pub fn print(&self) {
        let mut out = BufWriter::new(stdout().lock());
        for c in self {
            write!(out, "{c}").unwrap();
        }

        write!(out, "\n").unwrap();
        out.flush().unwrap();
    }

    fn resize(&mut self, n: usize) {
        // reset start before changing len
        self.start = self.buf.len();

        self.buf.resize(n, ' ');
        self.end = self.buf.len();
    }

    fn gap_filled(&mut self) -> bool {
        self.start >= self.end
    }
}
