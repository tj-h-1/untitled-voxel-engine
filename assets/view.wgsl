struct Vertex {

    @location(0) pos: vec3f,
    @location(1) color: vec3f,
    @location(2) normal: vec3f,
    @location(3) ao: vec4f,
    @location(4) uv: vec2f,
};

struct VertexOutput {

    @builtin(position) clip_position: vec4f,
    @location(0) color: vec3f,
    @location(1) normal: vec3f,
    @location(2) @interpolate(flat) ao: vec4f,
    @location(3) uv: vec2f,
};

struct Uniforms {

    view_projection_mat: mat4x4f,
    light_dir: vec3f,
};

@group(0) @binding(0) var<uniform> uniforms: Uniforms;

@vertex
fn vs_main(v: Vertex) -> VertexOutput {

    var out: VertexOutput;
    out.clip_position = uniforms.view_projection_mat * vec4f(v.pos, 1.0);
    out.color = v.color;
    out.normal = v.normal;
    out.ao = v.ao;
    out.uv = v.uv;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {

    let normal = normalize(in.normal);
    let light_dir = normalize(uniforms.light_dir);
    let sky_amount = clamp(normal.y * 0.5 + 0.5, 0.0, 1.0);
    let sky_color = vec3f(0.43, 0.62, 0.92);
    let ground_color = vec3f(0.24, 0.18, 0.12);
    let ambient = mix(ground_color, sky_color, sky_amount) * 0.55;
    let sunlight_amount = max(dot(normal, light_dir), 0.0);
    let sunlight = vec3f(1.0, 0.84, 0.63) * sunlight_amount * 0.8;
    let ao_bottom = mix(in.ao.x, in.ao.y, in.uv.x);
    let ao_top = mix(in.ao.w, in.ao.z, in.uv.x);
    let ao = mix(ao_bottom, ao_top, in.uv.y);
    let lighting = ambient * ao + sunlight * (0.75 + 0.25 * ao);

    return vec4<f32>(in.color * lighting, 1.0);
}