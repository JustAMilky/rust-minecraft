use glam::IVec3;

use crate::blockdata::blockstate::BlockState;
use crate::modeldata::{model::*, modelregistry::*};

#[allow(unused_variables, dead_code)]
pub trait Block {
    fn name(&self) -> &str;
    fn is_solid(&self) -> bool;
    fn get_model(&self, state: &BlockState) -> BlockModel;
    fn on_place(&self, pos: IVec3);
    fn on_interact(&self, pos: IVec3);
}

pub struct Air;

impl Block for Air {
    fn name(&self) -> &str {
        "Air"
    }
    fn is_solid(&self) -> bool {
        false
    }
    fn get_model(&self, _: &BlockState) -> BlockModel {
        air_model()
    }
    fn on_interact(&self, _pos: IVec3) {}
    fn on_place(&self, _pos: IVec3) {}
}

pub struct Stone;

impl Block for Stone {
    fn name(&self) -> &str {
        "Stone"
    }
    fn is_solid(&self) -> bool {
        true
    }
    fn get_model(&self, _: &BlockState) -> BlockModel {
        stone_model()
    }
    fn on_interact(&self, _pos: IVec3) {}
    fn on_place(&self, _pos: IVec3) {}
}

pub struct Dirt;

impl Block for Dirt {
    fn name(&self) -> &str {
        "Dirt"
    }
    fn is_solid(&self) -> bool {
        true
    }
    fn get_model(&self, _: &BlockState) -> BlockModel {
        dirt_model()
    }
    fn on_interact(&self, _pos: IVec3) {}
    fn on_place(&self, _pos: IVec3) {}
}

pub struct Grass;

impl Block for Grass {
    fn name(&self) -> &str {
        "Grass Block"
    }
    fn is_solid(&self) -> bool {
        true
    }
    fn get_model(&self, _: &BlockState) -> BlockModel {
        grass_model()
    }
    fn on_interact(&self, _pos: IVec3) {}
    fn on_place(&self, _pos: IVec3) {}
}

pub struct Leaves;

impl Block for Leaves {
    fn name(&self) -> &str {
        "Leaves"
    }
    fn is_solid(&self) -> bool {
        true
    }
    fn get_model(&self, _: &BlockState) -> BlockModel {
        leaves_model()
    }
    fn on_interact(&self, _pos: IVec3) {}
    fn on_place(&self, _pos: IVec3) {}
}

pub struct Log;

impl Block for Log {
    fn name(&self) -> &str {
        "Log"
    }
    fn is_solid(&self) -> bool {
        true
    }
    fn get_model(&self, _: &BlockState) -> BlockModel {
        log_model()
    }
    fn on_interact(&self, _pos: IVec3) {}
    fn on_place(&self, _pos: IVec3) {}
}
