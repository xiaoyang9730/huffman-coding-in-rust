#![allow(unused)]

mod huffman_coding;

use std::fs::File;
use std::io::{self, BufWriter, Write};

use huffman_coding::*;

include!(concat!(env!("OUT_DIR"), "\\constants.rs"));

fn encode() -> io::Result<String> {
    let filename = std::env::args().nth(1).unwrap();

    println!("Opening file for encoding: {filename}");
    let mut encoder = Encoder::open(&filename)?;

    let output_filename = format!("{filename}.huffman-coding");
    println!("Writing to: {output_filename}");
    encoder.write_to(&output_filename)?;

    println!("Encoding done.");
    Ok(output_filename)
}

fn main() -> io::Result<()> {
    let encoded_filename = encode()?;
    let decoded_filename = format!("{encoded_filename}.decoded");

    println!("Opening file for decoding: {encoded_filename}");
    println!("Writing to: {decoded_filename}");
    let mut buf_writer = BufWriter::new(File::create(&decoded_filename)?);
    for byte in Decoder::open(&encoded_filename)? {
        buf_writer.write(&[byte])?;
    }
    buf_writer.flush()?;
    println!("Decoding done.");

    Ok(())
}
