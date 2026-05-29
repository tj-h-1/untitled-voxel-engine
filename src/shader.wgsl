struct Vertex {

    @location(0) pos: vec3f,
    @location(1) color: vec3f,
};

struct VertexOutput {

    @builtin(position) clip_position: vec4f,
    @location(0) color: vec3f,
};

struct Uniforms {

    view_projection_mat: mat4x4f,
};

@group(0) @binding(0) var<uniform> uniforms: Uniforms;

@vertex
fn vs_main(v: Vertex) -> VertexOutput {

    var out: VertexOutput;
    out.clip_position = uniforms.view_projection_mat * vec4f(v.pos, 1.0);
    out.color = v.color;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {

    return vec4<f32>(in.color, 1.0);
}