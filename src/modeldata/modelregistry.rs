use std::{collections::HashMap, vec};

use crate::{modeldata::model::*, texture::TextureId, utils::direction::Direction};

pub fn populate_model_registry(model_registry: &mut ModelRegistry) {
    model_registry.models =
        HashMap::from([(ModelId::Air, air_model()), (ModelId::Stone, stone_model())]);
}

pub fn air_model() -> BlockModel {
    BlockModel { elements: vec![] }
}

pub fn stone_model() -> BlockModel {
    BlockModel {
        elements: vec![ModelElement {
            from: [0.0, 0.0, 0.0],
            to: [16.0, 16.0, 16.0],
            faces: HashMap::from([
                (
                    Direction::Up,
                    ModelFace {
                        uv: [0.0, 0.0, 16.0, 16.0],
                        cullface: Direction::Up,
                        texture: "all",
                    },
                ),
                (
                    Direction::Down,
                    ModelFace {
                        uv: [0.0, 0.0, 16.0, 16.0],
                        cullface: Direction::Down,
                        texture: "all",
                    },
                ),
                (
                    Direction::North,
                    ModelFace {
                        uv: [0.0, 0.0, 16.0, 16.0],
                        cullface: Direction::North,
                        texture: "all",
                    },
                ),
                (
                    Direction::South,
                    ModelFace {
                        uv: [0.0, 0.0, 16.0, 16.0],
                        cullface: Direction::South,
                        texture: "all",
                    },
                ),
                (
                    Direction::East,
                    ModelFace {
                        uv: [0.0, 0.0, 16.0, 16.0],
                        cullface: Direction::East,
                        texture: "all",
                    },
                ),
                (
                    Direction::West,
                    ModelFace {
                        uv: [0.0, 0.0, 16.0, 16.0],
                        cullface: Direction::West,
                        texture: "all",
                    },
                ),
            ]),
            textures: HashMap::from([("all", TextureId::Stone)]),
        }],
    }
}

pub fn dirt_model() -> BlockModel {
    let mut model = stone_model();
    model.elements[0].textures = HashMap::from([("all", TextureId::Dirt)]);
    model
}

pub fn grass_model() -> BlockModel {
    BlockModel {
        elements: vec![ModelElement {
            from: [0.0, 0.0, 0.0],
            to: [16.0, 16.0, 16.0],
            faces: HashMap::from([
                (
                    Direction::Up,
                    ModelFace {
                        uv: [0.0, 0.0, 16.0, 16.0],
                        cullface: Direction::Up,
                        texture: "top",
                    },
                ),
                (
                    Direction::Down,
                    ModelFace {
                        uv: [0.0, 0.0, 16.0, 16.0],
                        cullface: Direction::Down,
                        texture: "bottom",
                    },
                ),
                (
                    Direction::North,
                    ModelFace {
                        uv: [0.0, 0.0, 16.0, 16.0],
                        cullface: Direction::North,
                        texture: "sides",
                    },
                ),
                (
                    Direction::South,
                    ModelFace {
                        uv: [0.0, 0.0, 16.0, 16.0],
                        cullface: Direction::South,
                        texture: "sides",
                    },
                ),
                (
                    Direction::East,
                    ModelFace {
                        uv: [0.0, 0.0, 16.0, 16.0],
                        cullface: Direction::East,
                        texture: "sides",
                    },
                ),
                (
                    Direction::West,
                    ModelFace {
                        uv: [0.0, 0.0, 16.0, 16.0],
                        cullface: Direction::West,
                        texture: "sides",
                    },
                ),
            ]),
            textures: HashMap::from([
                ("top", TextureId::GrassTop),
                ("sides", TextureId::GrassSide),
                ("bottom", TextureId::Dirt),
            ]),
        }],
    }
}

pub fn leaves_model() -> BlockModel {
    let mut model = stone_model();
    model.elements[0].textures = HashMap::from([("all", TextureId::Leaves)]);
    model
}

pub fn log_model() -> BlockModel {
    let mut model = grass_model();
    model.elements[0].textures = HashMap::from([
        ("top", TextureId::LogTop),
        ("sides", TextureId::LogSide),
        ("bottom", TextureId::LogTop),
    ]);
    model
}
