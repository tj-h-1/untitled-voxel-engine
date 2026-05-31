use wgpu::{BufferUsages, IndexFormat, RenderPass, util::BufferInitDescriptor, util::DeviceExt};

use glam::{IVec3, Mat4};

use crate::camera::frustum::Frustum;
use crate::renderer::renderer::RenderState;

pub fn chunk_buffer_upload(state: &mut RenderState, chunk_pos: IVec3) {

    let chunk_data = state.world.get_chunk_data(chunk_pos);
    let vertex_buffer = state.device.create_buffer_init(&BufferInitDescriptor {
        label: Some("Vertex Buffer"),
        contents: bytemuck::cast_slice(&chunk_data.vertices),
        usage: BufferUsages::VERTEX,
    });

    let index_buffer = state.device.create_buffer_init(&BufferInitDescriptor {
        label: Some("Index Buffer"),
        contents: bytemuck::cast_slice(&chunk_data.indices),
        usage: BufferUsages::INDEX,
    });

    let num_indices = chunk_data.indices.len() as u32;
    state.chunk_buffers.push((chunk_pos, vertex_buffer, index_buffer, num_indices));
}

pub fn frustum_cull(state: &mut RenderState, render_pass: &mut RenderPass) {

    let frustum: Frustum = Frustum::from_matrix(Mat4::from_cols_array_2d(&state.camera_uniform.view_proj));

    for (chunk_pos, vb, ib, index_count) in &state.chunk_buffers {
        if *index_count == 0 {
            continue;
        }
        if frustum.is_chunk_visible(*chunk_pos) {
            render_pass.set_vertex_buffer(0, vb.slice(..));
            render_pass.set_index_buffer(ib.slice(..), IndexFormat::Uint32);
            render_pass.draw_indexed(0..*index_count, 0, 0..1);
        }
    }           
}
    
