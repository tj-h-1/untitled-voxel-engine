pub type Voxel = u8;

pub const BLOCK_AIR: u8 = 0;
pub const BLOCK_GRASS: u8 = 1;
pub const BLOCK_DIRT: u8 = 2;
pub const BLOCK_STONE: u8 = 3;

pub fn block_color(block_type: Voxel) -> [f32; 3] {

    match block_type {
        BLOCK_AIR => [0.0, 0.0, 1.0],
        BLOCK_GRASS => [0.074, 0.08, 0.0275],
        BLOCK_DIRT => [0.074, 0.0353, 0.0275],
        BLOCK_STONE => [0.1, 0.1, 0.1],
        _ => [1.0, 0.0, 1.0],
    }
}