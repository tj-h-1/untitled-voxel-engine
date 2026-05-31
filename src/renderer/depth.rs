use wgpu::{
    Extent3d, Texture, TextureDescriptor, TextureFormat,
    TextureUsages, TextureView, TextureViewDescriptor,
};

use crate::renderer::renderer::RenderState;

pub fn depth_view(state: &mut RenderState, new_size: &winit::dpi::PhysicalSize<u32>) -> (TextureView, Texture) {

    let depth_texture: Texture = state.device.create_texture(&TextureDescriptor {

                            label: Some("Depth Texture"),
                            size: Extent3d {width: new_size.width, height: new_size.height, depth_or_array_layers: 1},
                            dimension: wgpu::TextureDimension::D2,
                            format: TextureFormat::Depth32Float,
                            mip_level_count: 1,
                            sample_count: 1,
                            usage: TextureUsages::RENDER_ATTACHMENT,
                            view_formats: &[],
                        });
                        let depth_view = depth_texture.create_view(&TextureViewDescriptor::default());
                        state.depth_texture = depth_texture.clone();
                        state.depth_view = depth_view.clone();
                        (depth_view, depth_texture)
}

pub fn resize(state: &mut RenderState, new_size: &winit::dpi::PhysicalSize<u32>) {

    if new_size.width > 0 && new_size.height > 0 {
        // redefine a new surface_config with only the new height and width
        let surface_config: &mut wgpu::wgt::SurfaceConfiguration<Vec<TextureFormat>> =
            &mut state.surface_config;

        surface_config.height = new_size.height;
        surface_config.width = new_size.width;
    }
}