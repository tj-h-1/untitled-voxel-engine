use wgpu::VertexAttribute;
use wgpu::VertexBufferLayout;
use wgpu::VertexFormat;
use wgpu::VertexStepMode;
use wgpu::BufferAddress;
use wgpu::VertexStepMode::Vertex as OtherVertex;


#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub color: [f32; 3],
    pub normal: [f32; 3],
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
        ],
    };
    vertex_buffer_layout
}