//! A module providing a BitWriter for writing individual bits to an underlying byte-oriented
//! writer. Bits are buffered until a full byte is formed, at which point the byte is written
//! to the underlying writer.

use std::io::{self, Write};

/// A writer that allows writing individual bits to an underlying byte-oriented writer.
///
/// Bits are buffered until a full byte is formed, at which point the byte is written
/// to the underlying writer.
pub struct BitWriter<W: Write> {
    // The underlying writer.
    inner: W,

    // Buffer to hold bits.
    buffer: u8,

    // Number of bits currently in the buffer.
    count: u8,
}

impl<W: Write> BitWriter<W> {
    /// Creates a new `BitWriter` that writes to the given underlying writer.
    pub fn new(output: W) -> Self {
        Self {
            inner: output,
            buffer: 0,
            count: 0,
        }
    }

    /// Writes a single bit to the underlying writer.
    ///
    /// # Errors
    /// This function will return an error if writing to the underlying writer fails.
    fn write_bit(&mut self, bit: bool) -> io::Result<()> {
        // Shift the buffer to the left to make room for the new bit
        self.buffer <<= 1;

        // Set the least significant bit if the input bit is true
        if bit {
            self.buffer |= 1;
        }

        // Increment the count of bits in the buffer
        self.count += 1;
        
        // If the buffer is full (8 bits), write it to the underlying writer
        if self.count == 8 {
            self.inner.write_all(&[self.buffer])?;
            
            self.buffer = 0;
            self.count = 0;
        }

        Ok(())
    }

    /// Writes multiple bits to the underlying writer.
    pub fn write_bits(&mut self, bits: &[bool]) -> io::Result<()> {
        // Write each bit individually
        for &bit in bits {
            self.write_bit(bit)?;
        }
        
        Ok(())
    }

    /// Flushes any remaining bits in the buffer to the underlying writer.
    ///
    /// If there are any bits left in the buffer that do not make up a full byte,
    /// they will be padded with zeros on the right to complete the byte before writing.
    ///
    /// # Errors
    /// This function will return an error if writing to the underlying writer fails.
    pub fn flush(&mut self) -> io::Result<()> {
        // If there are remaining bits in the buffer, pad with zeros and write
        if self.count > 0 {
            let missing_bits = 8 - self.count;

            // Shift the buffer to the left to pad with zeros
            self.buffer <<= missing_bits;

            self.inner.write_all(&[self.buffer])?;

            // Reset the buffer and count
            self.count = 0;
            self.buffer = 0;
        }

        // Flush the underlying writer
        self.inner.flush()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_write_exact_byte() {
        let mut output = Vec::new();
        {
            let mut writer = BitWriter::new(&mut output);
            
            for _ in 0..8 {
                writer.write_bit(true).unwrap();
            }
            writer.flush().unwrap(); 
        }

        assert_eq!(output, vec![0b11111111]);
    }

    #[test]
    fn test_msb_order() {
        let mut output = Vec::new();
        {
            let mut writer = BitWriter::new(&mut output);
            writer.write_bit(true).unwrap(); 
            writer.write_bit(false).unwrap();
            writer.write_bit(false).unwrap();
            writer.write_bit(false).unwrap();
            writer.write_bit(false).unwrap();
            writer.write_bit(false).unwrap();
            writer.write_bit(false).unwrap();
            writer.write_bit(false).unwrap();
        } 
        
        assert_eq!(output, vec![0b10000000]);
    }

    #[test]
    fn test_flush_padding() {
        let mut output = Vec::new();
        {
            let mut writer = BitWriter::new(&mut output);
            writer.write_bit(true).unwrap(); 
            writer.write_bit(false).unwrap();
            writer.write_bit(true).unwrap(); 
            
            writer.flush().unwrap();
        }

        assert_eq!(output, vec![0b10100000]);
    }

    #[test]
    fn test_multiple_bytes_with_flush() {
        let mut output = Vec::new();
        {
            let mut writer = BitWriter::new(&mut output);
            
            for _ in 0..12 {
                writer.write_bit(true).unwrap();
            }
            
            writer.flush().unwrap();
        }

        assert_eq!(output, vec![0xFF, 0xF0]);
    }

    #[test]
    fn test_write_bits_vector() {
        let mut output = Vec::new();
        {
            let mut writer = BitWriter::new(&mut output);
            let bits = vec![true, false, true];
            writer.write_bits(&bits).unwrap();
            writer.flush().unwrap();
        }

        assert_eq!(output, vec![0xA0]);
    }
}
