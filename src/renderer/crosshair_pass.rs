use crate::renderer::renderer::RenderState;


use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CrosshairVertex {
    pub position: [f32; 3],
    pub color: [f32; 3],
}

pub fn crosshair_pipeline_init(
    device: &wgpu::Device,
    config: &wgpu::SurfaceConfiguration,
) -> (wgpu::RenderPipeline, wgpu::BindGroup, wgpu::Buffer) {
    
    // initialise bind group layout
    let crosshair_bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("Crosshair bind group layout"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
            count: None,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
        }],
    });

    // initialise pipeline Layout
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("Crosshair Pipeline Layout"),
        bind_group_layouts: &[&crosshair_bind_group_layout],
        immediate_size: 0,
    });

    // load shaders
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("Crosshair Shader"),
        source: wgpu::ShaderSource::Wgsl(include_str!("../../assets/crosshair.wgsl").into()),
    });

    // initialise the render pipeline
    let crosshair_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("Crosshair Render Pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[
                wgpu::VertexBufferLayout {
                    // CRITICAL: Automatically calculates exact stride of the struct (24 bytes)
                    array_stride: std::mem::size_of::<CrosshairVertex>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            offset: 0,
                            shader_location: 0,
                            format: wgpu::VertexFormat::Float32x3,
                        },
                        wgpu::VertexAttribute {
                            offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                            shader_location: 1,
                            format: wgpu::VertexFormat::Float32x3,
                        },
                    ],
                }
            ],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: config.format,
                // Enable Alpha Blending so transparency works beautifully
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None, // disable backface culling for the crosshair
            polygon_mode: wgpu::PolygonMode::Fill,
            unclipped_depth: false,
            conservative: false,
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: false, 
            depth_compare: wgpu::CompareFunction::Always, 
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState {
            count: 1,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        multiview_mask: None,
        cache: None,
    });

    // initialise buffers & bind group
    let crosshair_uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Crosshair uniform buffer"),
        contents: &[0u8; 16], 
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });

    let crosshair_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("Crosshair bind group"),
        layout: &crosshair_bind_group_layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: crosshair_uniform_buffer.as_entire_binding(),
        }],
    });

    // update vertex data using our safe struct type
    let crosshair_vertices: &[CrosshairVertex] = &[
        CrosshairVertex { position: [-0.02,  0.02, 0.0], color: [1.0, 1.0, 1.0] }, // top left
        CrosshairVertex { position: [-0.02, -0.02, 0.0], color: [1.0, 1.0, 1.0] }, // bottom left
        CrosshairVertex { position: [ 0.02, -0.02, 0.0], color: [1.0, 1.0, 1.0] }, // bottom right
        
        CrosshairVertex { position: [ 0.02, -0.02, 0.0], color: [1.0, 1.0, 1.0] }, // bottom right
        CrosshairVertex { position: [ 0.02,  0.02, 0.0], color: [1.0, 1.0, 1.0] }, // top right
        CrosshairVertex { position: [-0.02,  0.02, 0.0], color: [1.0, 1.0, 1.0] }, // top left
    ];

    let crosshair_vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Crosshair vertex buffer"),
        contents: bytemuck::cast_slice(crosshair_vertices), 
        usage: wgpu::BufferUsages::VERTEX,
    });

    (crosshair_pipeline, crosshair_bind_group, crosshair_vertex_buffer)
}



pub fn render_crosshair(state: &RenderState, render_pass: &mut wgpu::RenderPass<'_>) {
    // temporarily force the viewport to full screen space for absolute clip positioning
    render_pass.set_viewport(0.0, 0.0, state.surface_config.width as f32, state.surface_config.height as f32, 0.0, 1.0);
    render_pass.set_scissor_rect(0, 0, state.surface_config.width, state.surface_config.height);

    render_pass.set_pipeline(&state.crosshair_pipeline);
    render_pass.set_bind_group(0, &state.crosshair_bind_group, &[]);
    render_pass.set_vertex_buffer(0, state.crosshair_vertex_buffer.slice(..));
    render_pass.draw(0..6, 0..1);
}