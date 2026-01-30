//! Huffman coding implementation for compressing and decompressing data.

use std::{collections::HashMap, io::{self, Read, Write}};

use crate::{huffman::{frequency::{FrequencyMap, count_frequencies}, table::encode, tree::HuffmanTree}, io::{reader::BitReader, writer::BitWriter}};

pub mod frequency;
pub mod table;
pub mod tree;
pub mod priority_queue;

/// Compress the data from the input reader and write the compressed data to the output writer.
pub fn compress<R: Read, W: Write>(input: &mut R, output: &mut W) -> io::Result<()> {
    // Read all data from input
    let mut buffer = Vec::new();
    input.read_to_end(&mut buffer)?;

    // Count frequencies
    let freq_map = count_frequencies(&buffer);
    
    // Build Huffman tree
    let tree = HuffmanTree::build(&freq_map);
    if tree.root.is_none() {
        return Ok(());
    }

    // Generate codes
    let codes = encode(&tree);

    // Write header
    write_header(output, buffer.len() as u64, &freq_map)?;

    // Write compressed data
    let mut bit_writer = BitWriter::new(output);
    for byte in buffer {
        let code = codes.get(&byte).expect("Code is missing for byte");
        bit_writer.write_bits(code)?;
    }

    // TODO: Implement drop trait for bitwriter so that flush is called when dropping
    bit_writer.flush()?;

    Ok(())
}

/// Decompress the data from the input reader and write the decompressed data to the output writer.
pub fn decompress<R: Read, W: Write>(input: &mut R, output: &mut W) -> io::Result<()> {
    // Read header
    let (original_bytes, freq_map) = read_header(input)?;

    // Rebuild Huffman tree
    let tree = HuffmanTree::build(&freq_map);
    if tree.root.is_none() {
        return Ok(());
    }

    let root_idx = tree.root.unwrap();
    let nodes = &tree.nodes;

    let mut bit_reader = BitReader::new(input);
    let mut bytes_written = 0;
    let mut current_node_idx = root_idx;

    // Decode bits
    while bytes_written < original_bytes {
        // Read next bit
        let bit = match bit_reader.read_bit()? {
            Some(b) => b,
            None => return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "File truncated")),
        };

        let node = &nodes[current_node_idx];

        // Traverse the tree
        if !bit {
            current_node_idx = node.left.unwrap();
        } else {
            current_node_idx = node.right.unwrap();
        }

        // If we reach a leaf node, write the symbol to output
        let current_node = &nodes[current_node_idx];
        if let Some(symbol) = current_node.symbol {
            output.write_all(&[symbol])?;
            bytes_written += 1;

            current_node_idx = root_idx;
        }
    }

    Ok(())
}

/// Write the header to the output writer.
///
/// The header contains:
/// * Total number of bytes in the original uncompressed data (8 bytes).
/// * Size of the frequency map (2 bytes).
/// * Frequency map: for each symbol (1 byte) and its frequency (8 bytes).
///
/// This information is necessary for decompression.
fn write_header<W: Write>(output: &mut W, total_bytes: u64, freq_map: &FrequencyMap) -> io::Result<()> {
    // Write total bytes
    output.write_all(&total_bytes.to_be_bytes())?; // to_be_bytes ensures that the program works for every CPU
    
    // Write frequency map size
    let map_size = freq_map.len() as u16;
    output.write_all(&map_size.to_be_bytes())?;

    // Write frequency map
    for (symbol, frequency) in freq_map {
        output.write_all(&[*symbol])?;
        output.write_all(&frequency.to_be_bytes())?;
    }

    Ok(())
}

/// Read the header from the input reader.
///
/// The header contains:
/// * Total number of bytes in the original uncompressed data (8 bytes).
/// * Size of the frequency map (2 bytes).
/// * Frequency map: for each symbol (1 byte) and its frequency (8 bytes).
///
/// This information is necessary for decompression.
fn read_header<R: Read>(input: &mut R) -> io::Result<(u64, FrequencyMap)> {
    // Read total bytes
    let mut len_buf = [0u8; 8];
    input.read_exact(&mut len_buf)?;
    let original_bytes = u64::from_be_bytes(len_buf);

    // Read frequency map size
    let mut map_size_buf = [0u8; 2];
    input.read_exact(&mut map_size_buf)?;
    let map_size = u16::from_be_bytes(map_size_buf);

    // Read frequency map
    let mut freq_map: FrequencyMap = HashMap::new();
    for _ in 0..map_size {
        let mut symbol_buf = [0u8; 1];
        input.read_exact(&mut symbol_buf)?;
        let symbol = symbol_buf[0];

        let mut freq_buf = [0u8; 8];
        input.read_exact(&mut freq_buf)?;
        let freq = u64::from_be_bytes(freq_buf);

        freq_map.insert(symbol, freq as usize);
    }

    Ok((original_bytes, freq_map))
}
