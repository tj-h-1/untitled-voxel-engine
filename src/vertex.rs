#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pos: [f32; 3],
    color: [f32; 3],
}

pub const VERTICES: &[Vertex] = &[
    // face 1
    Vertex { pos: [-1.0,  1.0, 1.0], color: [1.0, 0.0, 0.0],},
    Vertex { pos: [-1.0, -1.0, 1.0], color: [0.0, 1.0, 0.0],},
    Vertex { pos: [ 1.0, -1.0, 1.0], color: [0.0, 0.0, 1.0],},
    Vertex { pos: [ 1.0,  1.0, 1.0], color: [0.0, 0.0, 0.0],},

    // face 2 - for depth buffer testing
    Vertex { pos: [-1.0,  1.0, 0.0], color: [0.0, 0.0, 1.0],},
    Vertex { pos: [-1.0, -1.0, 0.0], color: [0.0, 1.0, 0.0],},
    Vertex { pos: [ 1.0, -1.0, 0.0], color: [1.0, 0.0, 0.0],},
    Vertex { pos: [ 1.0,  1.0, 0.0], color: [0.0, 0.0, 0.0],},
];

pub const INDICES: &[u16] = &[
    0, 1, 2, 
    0, 2, 3,
    
    4, 5, 6,
    4, 6, 7
    ];
