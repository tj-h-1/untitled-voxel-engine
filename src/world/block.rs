pub type Voxel = u8;

pub const BLOCK_AIR: u8 = 0;
pub const BLOCK_GRASS: u8 = 1;
pub const BLOCK_DIRT: u8 = 2;
pub const BLOCK_STONE: u8 = 3;

pub fn block_color(block_type: Voxel) -> [f32; 3] {

    match block_type {
        BLOCK_AIR => [0.0, 0.0, 1.0],
        BLOCK_GRASS => [0.075, 0.22, 0.025],
        BLOCK_DIRT => [0.20, 0.085, 0.035],
        BLOCK_STONE => [0.20, 0.21, 0.24],
        _ => [1.0, 0.0, 1.0],
    }
}