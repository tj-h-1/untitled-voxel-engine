#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub color: [f32; 3],
}

pub const VERTICES: &[Vertex] = &[
    // face 1
    Vertex { pos: [-0.5,  0.5, 0.5], color: [0.0, 0.0, 1.0],}, // 0
    Vertex { pos: [-0.5, -0.5, 0.5], color: [0.0, 1.0, 0.0],}, // 1
    Vertex { pos: [ 0.5, -0.5, 0.5], color: [1.0, 0.0, 0.0],}, // 2
    Vertex { pos: [ 0.5,  0.5, 0.5], color: [0.0, 0.0, 0.0],}, // 3

    // face 2
    Vertex { pos: [-0.5,  0.5, -0.5], color: [0.0, 0.0, 1.0],}, // 4
    Vertex { pos: [-0.5, -0.5, -0.5], color: [0.0, 1.0, 0.0],}, // 5
    Vertex { pos: [ 0.5, -0.5, -0.5], color: [1.0, 0.0, 0.0],}, // 6
    Vertex { pos: [ 0.5,  0.5, -0.5], color: [0.0, 0.0, 0.0],}, // 7

    // face 3
    Vertex { pos: [-0.5,  0.5, 0.5], color: [0.0, 0.0, 1.0],}, // 8
    Vertex { pos: [-0.5, -0.5, 0.5], color: [0.0, 1.0, 0.0],}, // 9
    Vertex { pos: [-0.5, -0.5, -0.5], color: [1.0, 0.0, 0.0],}, // 10
    Vertex { pos: [-0.5,  0.5, -0.5], color: [0.0, 0.0, 0.0],}, // 11

    // face 4
    Vertex { pos: [0.5,  0.5, 0.5], color: [0.0, 0.0, 1.0],}, // 12
    Vertex { pos: [0.5, -0.5, 0.5], color: [0.0, 1.0, 0.0],}, // 13
    Vertex { pos: [0.5, -0.5, -0.5], color: [1.0, 0.0, 0.0],}, // 14
    Vertex { pos: [0.5,  0.5, -0.5], color: [0.0, 0.0, 0.0],}, // 15

    // face 5
    Vertex { pos: [-0.5,  0.5, 0.5], color: [0.0, 0.0, 1.0],}, // 16
    Vertex { pos: [ 0.5,  0.5, 0.5], color: [0.0, 1.0, 0.0],}, // 17
    Vertex { pos: [ 0.5,  0.5, -0.5], color: [1.0, 0.0, 0.0],}, // 18
    Vertex { pos: [-0.5,  0.5, -0.5], color: [0.0, 0.0, 0.0],}, // 19

    // face 6
    Vertex { pos: [-0.5, -0.5, 0.5], color: [0.0, 0.0, 1.0],}, // 20
    Vertex { pos: [ 0.5, -0.5, 0.5], color: [0.0, 1.0, 0.0],}, // 21
    Vertex { pos: [ 0.5, -0.5, -0.5], color: [1.0, 0.0, 0.0],}, // 22
    Vertex { pos: [-0.5, -0.5, -0.5], color: [0.0, 0.0, 0.0],}, // 23

];

pub const INDICES: &[u16] = &[
    0, 1, 2, 
    0, 2, 3,
    
    6, 5, 4,
    7, 6, 4,

    11, 10, 9,
    11, 9, 8,

    12, 13, 14,
    12, 14, 15,

    16, 17, 18,
    16, 18, 19,

    22, 21, 20,
    23, 22, 20,
];
