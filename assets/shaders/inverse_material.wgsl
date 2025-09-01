struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

// Group 1 bindings for Material2d
@group(1) @binding(0) var world_texture: texture_2d<f32>;
@group(1) @binding(1) var world_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let color = textureSample(world_texture, world_sampler, in.uv);
    // Invert black/white based on world texture
    if (color.r > 0.5) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    } else {
        return vec4<f32>(1.0, 1.0, 1.0, 1.0);
    }
}
