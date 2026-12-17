use crate::blockdata::block::*;

#[derive(Clone, Debug, PartialEq)]
pub enum BlockState {
    Air,
    Stone,
    Dirt,
    Grass,
    Leaves,
    Log,
}

impl BlockState {
    pub fn get_block(&self) -> &dyn Block {
        match self {
            BlockState::Air => &Air,
            BlockState::Stone => &Stone,
            BlockState::Dirt => &Dirt,
            BlockState::Grass => &Grass,
            BlockState::Leaves => &Leaves,
            BlockState::Log => &Log,
        }
    }

    pub const ALL: [BlockState; 6] = [
        BlockState::Air,
        BlockState::Stone,
        BlockState::Dirt,
        BlockState::Grass,
        BlockState::Leaves,
        BlockState::Log,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }
}
