struct Vertex {

    @location(0) pos: vec3f,
    @location(1) color: vec3f,
}

struct VertexOutput {

    @builtin(position) clip_position: vec4f,
    @location(0) color: vec3f,
};

@vertex
fn vs_main(v: Vertex) -> VertexOutput {

    var out: VertexOutput;
    // let x: f32 = f32(1 - i32(in_vertex_index)) * 0.5;
    // let y: f32 = f32(i32(in_vertex_index & 1u) * 2 - 1) * 0.5;
    out.clip_position = vec4f(v.pos, 1.0);
    out.color = v.color;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {

    return vec4<f32>(in.color, 1.0);
}