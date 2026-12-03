use wgpu::VertexAttribute;
use wgpu::VertexBufferLayout;
use wgpu::VertexFormat;
use wgpu::VertexStepMode;
use wgpu::BufferAddress;


#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub color: [f32; 3],
    pub normal: [f32; 3],
    pub ao: [f32; 4],
    pub uv: [f32; 2],
}

pub fn vertex_buffer_layout() -> VertexBufferLayout<'static> {

        let vertex_buffer_layout: VertexBufferLayout<'_> = VertexBufferLayout{
        array_stride: size_of::<Vertex>() as BufferAddress,
        step_mode: VertexStepMode::Vertex,
        attributes: &[
            VertexAttribute {
                format: VertexFormat::Float32x3,
                offset: 0,
                shader_location: 0,
            },
            VertexAttribute {
                format: VertexFormat::Float32x3,
                offset: size_of::<[f32; 3]>() as BufferAddress,
                shader_location: 1,
            },
            VertexAttribute {
                format: VertexFormat::Float32x3,
                offset: size_of::<[f32; 6]>() as BufferAddress,
                shader_location: 2,
            },
            VertexAttribute {
                format: VertexFormat::Float32x4,
                offset: size_of::<[f32; 9]>() as BufferAddress,
                shader_location: 3,
            },
            VertexAttribute {
                format: VertexFormat::Float32x2,
                offset: size_of::<[f32; 13]>() as BufferAddress,
                shader_location: 4,
            },
        ],
    };
    vertex_buffer_layout
}