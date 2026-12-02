struct CameraUniforms {
    view_projection_mat: mat4x4f,
};

@group(0) @binding(0)
var<uniform> camera: CameraUniforms;

struct VertexInput {
    @location(0) position: vec3f,
};

@vertex
fn vs_main(vertex: VertexInput) -> @builtin(position) vec4f {
    return camera.view_projection_mat * vec4f(vertex.position, 1.0);
}

@fragment
fn fs_main() -> @location(0) vec4f {
    return vec4f(1.0, 0.85, 0.15, 1.0);
}
