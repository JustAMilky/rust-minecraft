use egui::Modal;

use crate::blockdata::blockstate::BlockState;

use crate::modeldata::model::{BlockModel, ModelElement, map_face_uv};
use crate::render::vertex::Vertex;
use crate::texture::TextureAtlas;
use crate::utils::direction::Direction;

#[derive(Clone, Copy)]
pub struct BakedFace {
    pub cull: Direction,
    pub verts: [Vertex; 4],
    pub indices: [u32; 6],
}

impl BlockModel {
    pub fn bake(&self, atlas: &TextureAtlas) -> Vec<BakedFace> {
        self.elements.iter().flat_map(|e| e.bake(atlas)).collect()
    }
}

impl ModelElement {
    pub fn bake(&self, atlas: &TextureAtlas) -> Vec<BakedFace> {
        let from = [
            self.from[0] / 16.0,
            self.from[1] / 16.0,
            self.from[2] / 16.0,
        ];
        let to = [self.to[0] / 16.0, self.to[1] / 16.0, self.to[2] / 16.0];

        let sel = |bit: u8, axis: usize| if bit == 0 { from[axis] } else { to[axis] };

        let mut baked = Vec::with_capacity(self.faces.len());

        for (direction, face) in &self.faces {
            let texture = self
                .textures
                .get(&face.texture)
                .expect("Model face references an undefined texture name");
            let region = atlas
                .regions
                .get(texture)
                .expect("Texture referenced by model is missing from atlas");

            let uv = [
                map_face_uv([face.uv[0], face.uv[1]], region, atlas),
                map_face_uv([face.uv[2], face.uv[1]], region, atlas),
                map_face_uv([face.uv[2], face.uv[3]], region, atlas),
                map_face_uv([face.uv[0], face.uv[3]], region, atlas),
            ];

            let (corners, uv_order, indices): ([[u8; 3]; 4], [usize; 4], [u32; 6]) = match direction
            {
                Direction::Down => (
                    [[0, 0, 0], [1, 0, 0], [1, 0, 1], [0, 0, 1]],
                    [0, 1, 2, 3],
                    [0, 1, 2, 0, 2, 3],
                ),
                Direction::Up => (
                    [[0, 1, 0], [1, 1, 0], [1, 1, 1], [0, 1, 1]],
                    [0, 1, 2, 3],
                    [0, 2, 1, 0, 3, 2],
                ),
                Direction::East => (
                    [[1, 1, 0], [1, 0, 0], [1, 0, 1], [1, 1, 1]],
                    [0, 1, 2, 3],
                    [0, 2, 1, 0, 3, 2],
                ),
                Direction::West => (
                    [[0, 1, 0], [0, 0, 0], [0, 0, 1], [0, 1, 1]],
                    [0, 1, 2, 3],
                    [0, 1, 2, 0, 2, 3],
                ),
                Direction::South => (
                    [[0, 1, 1], [1, 1, 1], [1, 0, 1], [0, 0, 1]],
                    [0, 3, 2, 1],
                    [0, 2, 1, 0, 3, 2],
                ),
                Direction::North => (
                    [[0, 1, 0], [1, 1, 0], [1, 0, 0], [0, 0, 0]],
                    [0, 3, 2, 1],
                    [0, 1, 2, 0, 2, 3],
                ),
            };

            let verts = std::array::from_fn(|i| Vertex {
                position: [
                    sel(corners[i][0], 0),
                    sel(corners[i][1], 1),
                    sel(corners[i][2], 2),
                ],
                colour: [1.0, 1.0, 1.0],
                uv: uv[uv_order[i]],
            });

            baked.push(BakedFace {
                cull: face.cullface,
                verts,
                indices,
            });
        }

        baked
    }
}

pub struct BakedModels {
    by_state: Vec<Vec<BakedFace>>,
}

impl BakedModels {
    pub fn new(atlas: &TextureAtlas) -> Self {
        let by_state = BlockState::ALL
            .iter()
            .enumerate()
            .map(|(i, s)| s.get_block().get_model(s).bake(atlas))
            .collect();

        Self { by_state }
    }

    pub fn faces(&self, state: BlockState) -> &[BakedFace] {
        &self.by_state[state.index()]
    }
}
