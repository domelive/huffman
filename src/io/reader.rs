//! A module providing a BitReader for reading individual bits from a byte-oriented reader.
//! Bits are buffered until a full byte is read from the underlying reader.

use std::io::{self, Read};

/// A reader that allows reading individual bits from an underlying byte-oriented reader.
///
/// Bits are buffered until a full byte is read from the underlying reader.
pub struct BitReader<R: Read> {
    // The underlying reader.
    inner: R,

    // Buffer to hold bits.
    buffer: u8,

    // Number of bits remaining in the buffer.
    count: u8,
}

impl<R: Read> BitReader<R> {
    /// Creates a new `BitWriter` that writes to the given underlying writer.
    pub fn new(input: R) -> Self {
        Self {
            inner: input,
            buffer: 0,
            count: 0,
        }
    }

    /// Reads a single bit from the underlying reader.
    /// 
    /// # Errors
    /// This function will return an error if reading from the underlying reader fails.
    /// the end of the stream is reached, it returns `Ok(None)`.
    pub fn read_bit(&mut self) -> io::Result<Option<bool>> {
        // If no bits are left in the buffer, read a new byte
        if self.count == 0 {
            let mut buffer = [0u8; 1];
            let bytes_read = self.inner.read(&mut buffer)?;

            if bytes_read == 0 {
                return Ok(None);
            }

            self.buffer = buffer[0];
            self.count = 8;
        }

        // Extract the next bit from the buffer
        let bit = (self.buffer & 0x80) != 0;

        // Shift the buffer to the left to discard the read bit
        self.buffer <<= 1;

        // Decrement the count of remaining bits
        self.count -= 1;

        Ok(Some(bit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_read_single_byte() {
        let data = vec![0b10100000];
        let cursor = Cursor::new(data);
        let mut reader = BitReader::new(cursor);

        assert_eq!(reader.read_bit().unwrap(), Some(true)); 
        assert_eq!(reader.read_bit().unwrap(), Some(false));
        assert_eq!(reader.read_bit().unwrap(), Some(true)); 
        assert_eq!(reader.read_bit().unwrap(), Some(false));
    }

    #[test]
    fn test_read_across_boundary() {
        let data = vec![0xFF, 0x01];
        let cursor = Cursor::new(data);
        let mut reader = BitReader::new(cursor);
        
        for _ in 0..8 {
            assert_eq!(reader.read_bit().unwrap(), Some(true));
        }

        assert_eq!(reader.read_bit().unwrap(), Some(false)); // 0
        assert_eq!(reader.read_bit().unwrap(), Some(false)); // 0
        
        for _ in 0..5 { reader.read_bit().unwrap(); }
        
        assert_eq!(reader.read_bit().unwrap(), Some(true)); 
    }

    #[test]
    fn test_eof() {
        let data = vec![0xFF];
        let cursor = Cursor::new(data);
        let mut reader = BitReader::new(cursor);

        for _ in 0..8 { reader.read_bit().unwrap(); }

        assert_eq!(reader.read_bit().unwrap(), None);
    }
}
