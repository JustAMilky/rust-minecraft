use egui::mutex::Mutex;
use std::collections::HashMap;
use std::sync::Arc;

use crate::modeldata::oven::BakedModels;
use crate::render::vertex::Vertex;
use crate::worldgen::structure::structure::StructureStart;
use crate::{blockdata::blockstate::BlockState, render::mesh::Mesh, utils::direction::Direction};
use glam::IVec3;

pub const CHUNK_SIZE: i32 = 16;

#[derive(Clone)]
pub struct Chunk {
    pub generated: bool,
    pub meshed: bool,
    pub needs_remesh: bool,
    pub was_edge: bool,

    palette: Vec<BlockState>,
    bits_per_entry: u8,
    blocks: Vec<u64>,
    pub mesh: Mesh,

    pub structure_starts: Vec<StructureStart>,
}

pub fn get_chunk_neighbours(
    chunks: Arc<Mutex<HashMap<IVec3, Chunk>>>,
    chunk_pos: IVec3,
) -> HashMap<Direction, Chunk> {
    let mut neighbours = HashMap::new();

    for d in Direction::ALL {
        let neighbour_pos = d.rel_vec() + chunk_pos;

        if let Some(c) = chunks.lock().get(&neighbour_pos) {
            neighbours.insert(d, c.clone());
        }
    }

    neighbours
}

impl Chunk {
    pub fn new() -> Self {
        let bits_per_entry = 2;
        let entries_per_word = 64 / bits_per_entry as usize;
        let block_count = CHUNK_SIZE.pow(3) as usize;

        Self {
            generated: false,
            meshed: false,
            needs_remesh: false,
            palette: vec![BlockState::Air],
            bits_per_entry,
            blocks: vec![0; block_count.div_ceil(entries_per_word)],
            mesh: Mesh::new(),
            was_edge: false,
            structure_starts: Vec::new(),
        }
    }

    fn get_word_and_bit_offset(&self, block_index: usize) -> (usize, usize) {
        let entries_per_word = 64 / self.bits_per_entry as usize;

        let word_index = block_index / entries_per_word;
        let entry_index = block_index % entries_per_word;

        let bit_offset = entry_index * self.bits_per_entry as usize;

        (word_index, bit_offset)
    }

    pub fn index(pos: IVec3) -> usize {
        (pos.x + CHUNK_SIZE * (pos.y + CHUNK_SIZE * pos.z)) as usize
    }

    pub fn get_block_at_index(&self, index: usize) -> &BlockState {
        let (word_index, bit_offset) = self.get_word_and_bit_offset(index);

        let mask = (1u64 << self.bits_per_entry) - 1;

        let palette_index = (self.blocks[word_index] >> bit_offset) & mask;

        &self.palette[palette_index as usize]
    }

    pub fn get_block_at(&self, pos: IVec3) -> &BlockState {
        let block_index = Self::index(pos);
        self.get_block_at_index(block_index)
    }

    pub fn set_block_at(&mut self, pos: IVec3, block: BlockState) {
        let block_index = Self::index(pos);

        let palette_index = match self.palette.iter().position(|b| *b == block) {
            Some(index) => index,
            None => {
                self.palette.push(block);
                self.palette.len() - 1
            }
        };

        let new_bits = (usize::BITS - (self.palette.len() - 1).leading_zeros()).max(1) as u8;

        if new_bits > self.bits_per_entry {
            let old_bits = self.bits_per_entry;
            let old_entries_per_word = 64 / old_bits as usize;
            let new_entries_per_word = 64 / new_bits as usize;

            let block_count = CHUNK_SIZE.pow(3) as usize;
            let new_word_count = block_count.div_ceil(new_entries_per_word);

            let mut new_blocks = vec![0u64; new_word_count];

            for i in 0..block_count {
                let old_word = i / old_entries_per_word;
                let old_entry = i % old_entries_per_word;
                let old_offset = old_entry * old_bits as usize;
                let old_mask = (1u64 << old_bits) - 1;

                let index = (self.blocks[old_word] >> old_offset) & old_mask;

                let new_word = i / new_entries_per_word;
                let new_entry = i % new_entries_per_word;
                let new_offset = new_entry * new_bits as usize;

                new_blocks[new_word] |= index << new_offset;
            }

            self.blocks = new_blocks;
            self.bits_per_entry = new_bits;
        }

        let entries_per_word = 64 / self.bits_per_entry as usize;

        let word_index = block_index / entries_per_word;
        let entry_index = block_index % entries_per_word;
        let bit_offset = entry_index * self.bits_per_entry as usize;

        let mask = (1u64 << self.bits_per_entry) - 1;

        self.blocks[word_index] &= !(mask << bit_offset);
        self.blocks[word_index] |= (palette_index as u64) << bit_offset;
    }
}

pub fn gen_chunk_mesh(
    chunk_pos: IVec3,
    chunk: &Chunk,
    neighbours: HashMap<Direction, Chunk>,
    baked: &Arc<BakedModels>,
) -> Mesh {
    let mut mesh = Mesh::new();

    let size = CHUNK_SIZE as usize;
    let chunk_origin = chunk_pos * CHUNK_SIZE;

    for index in 0..CHUNK_SIZE.pow(3) as usize {
        let block = chunk.get_block_at_index(index);
        if matches!(block, BlockState::Air) {
            continue;
        }

        let x = index % size;
        let y = (index / size) % size;
        let z = index / (size * size);

        let local_pos = IVec3::new(x as i32, y as i32, z as i32);

        let mut cull_mask: u8 = 0;

        for d in Direction::ALL {
            let neighbour = local_pos + d.rel_vec();

            let solid = if neighbour.x >= 0
                && neighbour.x < CHUNK_SIZE
                && neighbour.y >= 0
                && neighbour.y < CHUNK_SIZE
                && neighbour.z >= 0
                && neighbour.z < CHUNK_SIZE
            {
                chunk.get_block_at(neighbour).get_block().is_solid()
            } else {
                match neighbours.get(&d) {
                    Some(neighbour_chunk) => {
                        let wrapped = IVec3::new(
                            neighbour.x.rem_euclid(CHUNK_SIZE),
                            neighbour.y.rem_euclid(CHUNK_SIZE),
                            neighbour.z.rem_euclid(CHUNK_SIZE),
                        );
                        neighbour_chunk.get_block_at(wrapped).get_block().is_solid()
                    }
                    None => true,
                }
            };

            if solid {
                cull_mask |= d.bit();
            }
        }

        if cull_mask == 0b11_1111 {
            continue;
        }

        let pos = (chunk_origin + local_pos).as_vec3();

        for f in baked.faces(block.clone()) {
            if cull_mask & f.cull.bit() != 0 {
                continue;
            }

            let base = mesh.vertices.len() as u32;
            mesh.vertices.extend(f.verts.iter().map(|v| Vertex {
                position: [
                    v.position[0] + pos.x,
                    v.position[1] + pos.y,
                    v.position[2] + pos.z,
                ],
                ..*v
            }));
            mesh.indicies.extend(f.indices.iter().map(|i| base + i));
        }
    }

    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_storage_is_packed_and_preserves_blocks_across_words() {
        let mut chunk = Chunk::new();
        let last = CHUNK_SIZE - 1;

        assert_eq!(
            chunk.blocks.len(),
            (CHUNK_SIZE.pow(3) as usize).div_ceil(32)
        );

        chunk.set_block_at(IVec3::new(0, 0, 0), BlockState::Stone);
        chunk.set_block_at(IVec3::new(last, 0, 0), BlockState::Dirt);
        chunk.set_block_at(IVec3::new(0, 1, 0), BlockState::Grass);
        chunk.set_block_at(IVec3::new(last, last, last), BlockState::Stone);

        assert_eq!(chunk.get_block_at_index(0), &BlockState::Stone);
        assert_eq!(chunk.get_block_at_index(last as usize), &BlockState::Dirt);
        assert_eq!(
            chunk.get_block_at_index(CHUNK_SIZE as usize),
            &BlockState::Grass
        );
        assert_eq!(
            chunk.get_block_at_index(CHUNK_SIZE.pow(3) as usize - 1),
            &BlockState::Stone
        );
    }
}
