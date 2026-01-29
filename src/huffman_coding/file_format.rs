use crate::PKG_VERSION_U32;
use super::ReconstructionRecipe;

pub(super) struct FileHeader {
    version: u32,
    num_of_bits: u64,
    reconstruction_recipe: ReconstructionRecipe,
}

impl FileHeader {
    /// - version (4 bytes)
    /// - num_of_bits (8 bytes)
    /// - reconstruction_recipe (256 + 255 = 511 bytes)
    /// - padding (1 byte)
    pub const LENGTH: usize = 4 + 8 + 511 + 1;

    pub fn to_vec(num_of_bits: u64, reconstruction_recipe: &ReconstructionRecipe) -> Vec<u8> {
        let result = [
            &PKG_VERSION_U32.to_be_bytes()[..],
            &num_of_bits.to_be_bytes()[..],
            &reconstruction_recipe.initial_state[..],
            &reconstruction_recipe.insert_position_sequence[..],
            &[0xFFu8][..]
        ].concat();
        assert_eq!(Self::LENGTH, result.len());
        result
    }
}

impl From<&[u8]> for FileHeader {
    fn from(value: &[u8]) -> Self {
        todo!()
    }
}
