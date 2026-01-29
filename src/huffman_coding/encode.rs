use std::array;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Seek, SeekFrom, Write};
use std::path::Path;

use super::*;
use super::utils::for_each_filled_buf;
use crate::huffman_coding::file_format::FileHeader;

type MessageFrequencyTable = [u64; 256];

struct MessageFrequency {
    message: Box<Message>,
    frequency: u64,
}

pub struct Encoder {
    buf_reader: BufReader<File>,
    huffman_tree: HuffmanTree,
    reconstruction_recipe: ReconstructionRecipe,
    message_frequency_table: MessageFrequencyTable,
}

impl Encoder {
    pub fn open<P: AsRef<Path>>(path: P) -> io::Result<Self> {
        let mut buf_reader = BufReader::new(File::open(path)?);
        let (huffman_tree, reconstruction_recipe, message_frequency_table) = construct_huffman_tree(&mut buf_reader)?;
        Ok(Self { buf_reader, huffman_tree, reconstruction_recipe, message_frequency_table })
    }

    pub fn write_to<P: AsRef<Path>>(mut self, path: P) -> io::Result<()> {
        let mut buf_writer = BufWriter::new(File::create(path)?);
        let coding_string_table = generate_coding_string_table(&self.huffman_tree);

        // Header

        let num_of_bits = coding_string_table
            .iter()
            .zip(self.message_frequency_table.iter())
            .map(|(coding, frequency)| coding.len() as u64 * frequency)
            .fold(0, |acc, x| acc + x);

        buf_writer.write(&FileHeader::to_vec(num_of_bits, &self.reconstruction_recipe))?;

        // Data

        self.buf_reader.seek(SeekFrom::Start(0));
        let mut bit_counter: u64 = 0;
        let mut byte: u8 = 0;
        for_each_filled_buf(&mut self.buf_reader, |buf| {
            for &message in buf {
                for ch in coding_string_table[message as usize].chars() {
                    let bit: u8 = match ch {
                        '0' => 0,
                        '1' => 1,
                        _ => panic!("Impossible character {} in coding string", ch),
                    };
                    byte = (byte >> 1) + (bit << 7);
                    bit_counter += 1;
                    if bit_counter % 8 == 0 {
                        buf_writer.write(&[byte]);
                    }
                }
            }
        });
        assert_eq!(num_of_bits, bit_counter);
        while bit_counter % 8 != 0 {
            byte >>= 1;
            bit_counter += 1;
        }
        buf_writer.write(&[byte]);
        buf_writer.flush()?;
        
        Ok(())
    }
}

fn construct_huffman_tree(buf_reader: &mut BufReader<File>) -> io::Result<(HuffmanTree, ReconstructionRecipe, MessageFrequencyTable)> {
    // Preparation

    let mut table: MessageFrequencyTable = [0; 256];

    buf_reader.seek(SeekFrom::Start(0));
    for_each_filled_buf(buf_reader, |buf| {
        buf.iter().for_each(|&message| table[message as usize] += 1);
    })?;

    let mut ensemble: Vec<MessageFrequency> = table
        .into_iter()
        .enumerate()
        .map(|(i, frequency)| MessageFrequency { message: Box::new(Message::Single(i as u8)), frequency })
        .collect();

    ensemble.sort_by(|mf1, mf2| mf2.frequency.cmp(&mf1.frequency));

    let mut recipe = ReconstructionRecipe {
        initial_state: array::from_fn(|i| {
            let &Message::Single(message) = &*ensemble[i].message else {
                panic!("Impossible value");
            };
            message
        }),
        insert_position_sequence: [0; 255],
    };

    // Construction (and reconstruction recipe recording) starts here

    for insert_position in &mut recipe.insert_position_sequence {
        let less_possible = ensemble.pop().unwrap();
        let more_possible = ensemble.pop().unwrap();
        let composite_frequency = more_possible.frequency + less_possible.frequency;
        let composite_message = Box::new(Message::Composite {
            more_possible: more_possible.message,
            less_possible: less_possible.message,
        });

        while (*insert_position as usize) < ensemble.len() {
            if ensemble[*insert_position as usize].frequency < composite_frequency { break } // < gives me the same tree as in the 1951 paper, <= gives me a more balanced tree
            *insert_position += 1;
        }
        ensemble.insert(
            *insert_position as usize,
            MessageFrequency { message: composite_message, frequency: composite_frequency }
        );
    }
    assert_eq!(1, ensemble.len());

    let root = ensemble.pop().unwrap().message;
    Ok((HuffmanTree { root }, recipe, table))
}

fn generate_coding_string_table(huffman_tree: &HuffmanTree) -> [String; 256] {
    let mut stack: Vec<(&Box<Message>, String)> = vec![(&huffman_tree.root, String::new())];
    let mut table = array::from_fn(|_| String::new());
    while let Some((message, coding)) = stack.pop() {
        match &**message {
            Message::Single(m) => {
                table[*m as usize] = coding;
            },
            Message::Composite { more_possible, less_possible } => {
                stack.push((more_possible, format!("{coding}0")));
                stack.push((less_possible, format!("{coding}1")));
            },
        }
    }
    table
}
