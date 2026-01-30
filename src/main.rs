//! A simple command-line interface for Huffman compression and decompression.
//! This program allows users to compress and decompress files using Huffman coding.

use std::{fs::File, io::{self, BufReader, BufWriter}, path::PathBuf, time::Instant};
use clap::{Parser, Subcommand};

use huffman::{compress, decompress};

/// Simple CLI for Huffman compression and decompression
#[derive(Parser)]
#[command(name = "Huffman Compressor")]
#[command(version = "1.0")]
#[command(about = "Compresses and decompresses any file", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Compress a file in a .huf format
    Compress {
        #[arg(value_name = "INPUT_FILE")]
        input: PathBuf,

        #[arg(value_name = "OUTPUT_FILE")]
        output: PathBuf,
    },

    /// Decompress a file in the original format
    Decompress {
        #[arg(value_name = "INPUT_FILE")]
        input: PathBuf,

        #[arg(value_name = "OUTPUT_FILE")]
        output: PathBuf,
    },
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();

    let (input_path, output_path, is_compress_mode) = match &cli.command {
        Commands::Compress { input, output } => (input, output, true),
        Commands::Decompress { input, output } => (input, output, false),
    };

    println!(
        "{} '{}' in '{}'...",
        if is_compress_mode { "Compressing" } else { "Decompressing di" },
        input_path.display(),
        output_path.display()
    );

    let input_file = File::open(input_path)?;
    let output_file = File::create(output_path)?;

    let mut input_reader = BufReader::new(input_file);
    let mut output_writer = BufWriter::new(output_file);

    let start_time = Instant::now();

    match cli.command {
        Commands::Compress { .. } => {
            compress(&mut input_reader, &mut output_writer)?;
        }
        Commands::Decompress { .. } => {
            decompress(&mut input_reader, &mut output_writer)?;
        }
    }

    println!("Operation completed in {:?}", start_time.elapsed());

    Ok(())
}
