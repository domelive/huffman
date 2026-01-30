//! A module for counting byte frequencies in a slice of bytes.

use std::{collections::HashMap};

/// A mapping from bytes to their frequency counts.
pub type FrequencyMap = HashMap<u8, usize>;

/// Counts the frequency of each byte in the given slice of bytes.
///
/// # Arguments
/// * `bytes` - A slice of bytes to analyze.
///
/// # Returns
/// A `FrequencyMap` where keys are bytes and values are their corresponding frequencies.
pub fn count_frequencies(bytes: &[u8]) -> FrequencyMap {
    let mut freq_map = HashMap::new();

    for &byte in bytes {
        freq_map
            .entry(byte)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    freq_map
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_frequencies() {
        let bytes = b"ABBA";
        let freqs = count_frequencies(bytes);

        assert_eq!(freqs.get(&b'A'), Some(&2));
        assert_eq!(freqs.get(&b'B'), Some(&2));
        assert_eq!(freqs.len(), 2);
    }

    #[test]
    fn test_empty_frequencies() {
        let bytes = b"";
        let freqs = count_frequencies(bytes);
        assert!(freqs.is_empty());
    }

    #[test]
    fn test_single_byte_frequencies() {
        let bytes = b"AAAAA";
        let freqs = count_frequencies(bytes);
        assert_eq!(freqs.get(&b'A'), Some(&5));
        assert_eq!(freqs.len(), 1);
    }
}
