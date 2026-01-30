## Huffman Compressor in Rust
A strict implementation of the Huffman compression algorithm written in Rust from scratch. This project is a Command Line Interface (CLI) tool capable of performing lossless compression and decompression on arbitrary files, handling Huffman tree construction, bit-level encoding, and header serialization without relying on external compression libraries.

## Features
+ __Lossless Compression__: Supports both text and binary files.
+ __Custom Header__: Stores the frequency map and original file size to allow accurate tree reconstruction and padding handling.
+ __Bit-Level Management__: Custom BitWriter and BitReader implementations for fine-grained bit manipulation.
+ __Deterministic Algorithm__: Robust tie-breaking strategy during tree construction to ensure consistency between compression and decompression environments.
+ __Efficient I/O__: Utilizes BufReader and BufWriter to minimize system calls and improve performance.

## Getting Started

### Prerequisites
+ __Rust & Cargo__: Ensure you have the Rust toolchain installed on your system.

### Compilation
To achieve maximum performance, compiling in `release` mode is recommended:

```Bash
cargo build --release
```

The executable will be located at `./target/release/huffman`.

## Usage
The general syntax is as follows:

```Bash
cargo run --release -- <mode> <input_file> <output_file>
```

Arguments:
+ `mode`: Can be either `compress` or `decompress`.
+ `input_file`: The path to the source file.
+ `output_file`: The path where the result will be saved.

## Examples

### 1. Compress A File
Compresses `input.txt` generating a binary file `archive.huf`:

```Bash
cargo run --release -- compress input.txt archive.huf
```

### 2. Decompress A File
Decompresses `archive.huf` back to the original text format:

```Bash
cargo run --release -- decompress archive.huf restored.txt
```

### 3. Verify Integrity
To verify that the decompressed file is byte-for-byte identical to the original (on Linux/Mac):

```Bash
diff input.txt restored.txt
# If no output is produced, the files are identical.
```

## Technical Details
The compressed file structure consists of a Header and a Body:

1. Header:
    + __Original Total Bytes__ (8 bytes, u64, Big Endian): Used to determine exactly when to stop reading, ignoring final padding bits.
    + __Frequency Map Size__ (2 bytes, u16, Big Endian): The number of entries in the map.
    + __Frequency Map__: A sequence of `[Symbol (1 byte)][Frequency (8 bytes)]` pairs.
2. Body:
    + The continuous sequence of bits compressed according to the generated Huffman tree.
    + Zero-padding at the end to complete the final byte.

