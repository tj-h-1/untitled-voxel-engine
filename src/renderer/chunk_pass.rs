use wgpu::{IndexFormat, RenderPass};

use glam::Mat4;

use crate::camera::frustum::Frustum;
use crate::renderer::renderer::RenderState;

pub fn draw_target_outline(state: &RenderState, render_pass: &mut RenderPass) {
    if state.targeted_block.is_none() {
        return;
    }

    render_pass.set_pipeline(&state.wireframe_pipeline);
    render_pass.set_vertex_buffer(0, state.target_outline_vertex_buffer.slice(..));
    render_pass.set_index_buffer(
        state.target_outline_index_buffer.slice(..),
        IndexFormat::Uint32,
    );
    render_pass.draw_indexed(0..24, 0, 0..1);
}

pub fn frustum_cull(state: &mut RenderState, render_pass: &mut RenderPass) {

    let frustum: Frustum = Frustum::from_matrix(Mat4::from_cols_array_2d(&state.camera_uniform.view_proj));

    for (chunk_pos, vb, ib, _, index_count, _) in &state.chunk_buffers {
        if *index_count == 0 {
            continue;
        }
        if frustum.is_chunk_visible(*chunk_pos) {
            render_pass.set_vertex_buffer(0, vb.slice(..));
            render_pass.set_index_buffer(ib.slice(..), IndexFormat::Uint32);
            render_pass.draw_indexed(0..*index_count, 0, 0..1);
        }
    }

    if state.wireframe_enabled {
        render_pass.set_pipeline(&state.wireframe_pipeline);
        for (chunk_pos, vertex_buffer, _, wireframe_buffer, _, wireframe_index_count) in
            &state.chunk_buffers
        {
            let Some(wireframe_buffer) = wireframe_buffer else {
                continue;
            };
            if *wireframe_index_count == 0 || !frustum.is_chunk_visible(*chunk_pos) {
                continue;
            }

            render_pass.set_vertex_buffer(0, vertex_buffer.slice(..));
            render_pass.set_index_buffer(wireframe_buffer.slice(..), IndexFormat::Uint32);
            render_pass.draw_indexed(0..*wireframe_index_count, 0, 0..1);
        }
    }
}
    
