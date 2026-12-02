use wgpu::BlendState;
use wgpu::ColorTargetState;
use wgpu::ColorWrites;
use wgpu::DepthBiasState;
use wgpu::DepthStencilState;
use wgpu::Device;
use wgpu::Face;
use wgpu::FragmentState;
use wgpu::FrontFace;
use wgpu::MultisampleState;
use wgpu::PipelineCompilationOptions;
use wgpu::PipelineLayout;
use wgpu::PipelineLayoutDescriptor;
use wgpu::PolygonMode;
use wgpu::PrimitiveState;
use wgpu::PrimitiveTopology;
use wgpu::RenderPipeline;
use wgpu::RenderPipelineDescriptor;
use wgpu::SurfaceConfiguration;
use wgpu::VertexState;
use wgpu::BindGroupLayout;

use wgpu::ShaderModule;
use wgpu::ShaderModuleDescriptor;
use wgpu::ShaderSource;
use wgpu::TextureFormat;
use wgpu::CompareFunction;
use wgpu::StencilState;

use crate::renderer::vertex;




pub fn create_pipeline(
    device: &Device,
    surface_config: &SurfaceConfiguration,
    bind_group_layout: &BindGroupLayout,
) -> RenderPipeline {
    create_mesh_pipeline(
        device,
        surface_config,
        bind_group_layout,
        include_str!("../../assets/view.wgsl"),
        PrimitiveTopology::TriangleList,
        Some(Face::Back),
        true,
        CompareFunction::Less,
        "Render Pipeline",
    )
}

pub fn create_wireframe_pipeline(
    device: &Device,
    surface_config: &SurfaceConfiguration,
    bind_group_layout: &BindGroupLayout,
) -> RenderPipeline {
    create_mesh_pipeline(
        device,
        surface_config,
        bind_group_layout,
        include_str!("../../assets/wireframe.wgsl"),
        PrimitiveTopology::LineList,
        None,
        false,
        CompareFunction::LessEqual,
        "Wireframe Pipeline",
    )
}

fn create_mesh_pipeline(
    device: &Device,
    surface_config: &SurfaceConfiguration,
    bind_group_layout: &BindGroupLayout,
    shader_source: &'static str,
    topology: PrimitiveTopology,
    cull_mode: Option<Face>,
    depth_write_enabled: bool,
    depth_compare: CompareFunction,
    label: &'static str,
) -> RenderPipeline {
    let shader: ShaderModule = device.create_shader_module(ShaderModuleDescriptor {
        label: Some(label),
        source: ShaderSource::Wgsl(shader_source.into()),
    });

    let pipeline_layout: PipelineLayout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
        label: Some(label),
        bind_group_layouts: &[bind_group_layout],
        immediate_size: 0,
    });

    let vertex_buffer_layout = vertex::vertex_buffer_layout();
    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(&pipeline_layout),
        vertex: VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            compilation_options: PipelineCompilationOptions::default(),
            buffers: &[vertex_buffer_layout],
        },
        fragment: Some(FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            compilation_options: PipelineCompilationOptions::default(),
            targets: &[Some(ColorTargetState {
                format: surface_config.format,
                blend: Some(BlendState::REPLACE),
                write_mask: ColorWrites::ALL,
            })],
        }),
        primitive: PrimitiveState {
            topology,
            strip_index_format: None,
            front_face: FrontFace::Ccw,
            cull_mode,
            unclipped_depth: false,
            polygon_mode: PolygonMode::Fill,
            conservative: false,
        },
        depth_stencil: Some(DepthStencilState {
            format: TextureFormat::Depth32Float,
            depth_write_enabled,
            depth_compare,
            bias: DepthBiasState::default(),
            stencil: StencilState::default(),
        }),
        multisample: MultisampleState {
            count: 1,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        multiview_mask: None,
        cache: None,
    })
}