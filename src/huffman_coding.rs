mod encode;
mod decode;
mod file_format;
mod utils;

use std::array;

#[derive(Debug, PartialEq, Eq)]
struct HuffmanTree {
    root: Box<Message>,
}

#[derive(Debug, PartialEq, Eq)]
enum Message {
    Single(u8),
    Composite {
        more_possible: Box<Message>,
        less_possible: Box<Message>,
    },
}

struct ReconstructionRecipe {
    initial_state: [u8; 256],
    insert_position_sequence: [u8; 255],
}

pub use encode::Encoder;
pub use decode::Decoder;
