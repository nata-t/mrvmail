use std::collections::VecDeque;
use std::io::{self, BufRead};

/// Lines of a file, each with its `LF` or `CRLF` kept, plus look-ahead and
/// put-back, which the separator check needs.
pub struct Lines<R> {
    inner: R,
    peeked: VecDeque<Vec<u8>>,
    /// Byte offset of the next line [`Lines::next_line`] returns.
    offset: u64,
}

impl<R: BufRead> Lines<R> {
    pub fn new(inner: R) -> Self {
        Self {
            inner,
            peeked: VecDeque::new(),
            offset: 0,
        }
    }

    /// Where the next line starts in the file.
    pub fn offset(&self) -> u64 {
        self.offset
    }

    /// The next line, or `None` at the end of the file.
    pub fn next_line(&mut self) -> io::Result<Option<Vec<u8>>> {
        let line = match self.peeked.pop_front() {
            Some(line) => Some(line),
            None => self.read_line()?,
        };
        if let Some(line) = &line {
            self.offset += line.len() as u64;
        }
        Ok(line)
    }

    /// Puts a line back, so the next call returns it again.
    pub fn put_back(&mut self, line: Vec<u8>) {
        self.offset -= line.len() as u64;
        self.peeked.push_front(line);
    }

    /// Up to `count` lines ahead, without consuming them. Fewer means the
    /// file ends sooner.
    pub fn peek(&mut self, count: usize) -> io::Result<&[Vec<u8>]> {
        while self.peeked.len() < count {
            match self.read_line()? {
                Some(line) => self.peeked.push_back(line),
                None => break,
            }
        }
        Ok(self.peeked.make_contiguous())
    }

    fn read_line(&mut self) -> io::Result<Option<Vec<u8>>> {
        let mut line = Vec::new();
        let read = self.inner.read_until(b'\n', &mut line)?;
        Ok((read > 0).then_some(line))
    }
}
