use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Bytes, Read, Seek, SeekFrom, Write};
use std::path::Path;

use super::*;
use super::utils::for_each_filled_buf;
use crate::huffman_coding::file_format::FileHeader;

pub struct Decoder;

impl Decoder {
    pub fn open<P: AsRef<Path>>(path: P) -> io::Result<DecodedBytes> {
        let mut buf_reader = BufReader::new(File::open(path)?);

        // Extract header

        let mut version_bytes = [0; 4];
        let mut num_of_bits_bytes = [0; 8];
        let mut reconstruction_recipe_initial_state = [0; 256];
        let mut reconstruction_recipe_insert_position_sequence = [0; 255];

        buf_reader.read_exact(&mut version_bytes[..])?;
        buf_reader.read_exact(&mut num_of_bits_bytes[..])?;
        buf_reader.read_exact(&mut reconstruction_recipe_initial_state[..])?;
        buf_reader.read_exact(&mut reconstruction_recipe_insert_position_sequence[..])?;
        buf_reader.seek(SeekFrom::Start(FileHeader::LENGTH as u64))?;
        let bytes = buf_reader.bytes();

        let expected_num_of_bits = u64::from_be_bytes(num_of_bits_bytes);

        // Reconstruction starts here

        let mut ensemble: Vec<Box<Message>> = reconstruction_recipe_initial_state
            .into_iter()
            .map(|message| Box::new(Message::Single(message)))
            .collect();

        for i in reconstruction_recipe_insert_position_sequence {
            let less_possible = ensemble.pop().unwrap();
            let more_possible = ensemble.pop().unwrap();
            let composite_message = Box::new(Message::Composite { more_possible, less_possible });
            ensemble.insert(i as usize, composite_message);
        }
        assert_eq!(1, ensemble.len());

        let huffman_tree = HuffmanTree { root: ensemble.pop().unwrap() };

        Ok(DecodedBytes { bytes, huffman_tree, expected_num_of_bits, current_bit: 0, current_byte: 0 })
    }
}

pub struct DecodedBytes {
    bytes: Bytes<BufReader<File>>,
    huffman_tree: HuffmanTree,
    expected_num_of_bits: u64,
    current_bit: u64,
    current_byte: u8,
}

impl Iterator for DecodedBytes {
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        assert!(self.current_bit <= self.expected_num_of_bits);
        if self.current_bit == self.expected_num_of_bits { return None; }

        let mut current_node = self.huffman_tree.root.as_ref();
        loop {
            match current_node {
                Message::Single(message) => return Some(*message),
                Message::Composite { more_possible, less_possible } => {
                    if self.current_bit % 8 == 0 {
                        self.current_byte = self.bytes.next().unwrap().unwrap();
                    }
                    let choice = (self.current_byte >> (self.current_bit % 8)) & 1;
                    current_node = if choice == 0 { more_possible.as_ref() } else { less_possible.as_ref() }
                }
            }
            self.current_bit += 1;
        }
    }
}
