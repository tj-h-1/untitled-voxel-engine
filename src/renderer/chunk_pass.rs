use wgpu::{IndexFormat, RenderPass};

use glam::Mat4;

use crate::camera::frustum::Frustum;
use crate::renderer::renderer::RenderState;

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
    
