@group(2) @binding(0)
var world_texture: texture_2d<f32>;

@group(2) @binding(1)
var world_sampler: sampler;

@group(2) @binding(2)
var<uniform> color_when_bg_white: vec4<f32>;

@group(2) @binding(3)
var<uniform> color_when_bg_black: vec4<f32>;

@fragment
fn fragment(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let dim = textureDimensions(world_texture);
    let uv = pos.xy / vec2<f32>(dim);

    let color = textureSample(world_texture, world_sampler, uv);
    if (color.r > 0.5) {
        return color_when_bg_white;
    } else {
        return color_when_bg_black;
    }
}
