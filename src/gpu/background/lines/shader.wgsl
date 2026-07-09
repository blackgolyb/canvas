struct LineBackground {
    origin_x: i32,
    origin_y: i32,
    spacing: f32,
    half_width: f32,
    background_color: vec4<f32>,
    line_color: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> background: LineBackground;

@group(0) @binding(1)
var background_texture: texture_storage_2d<rgba8unorm, write>;

fn premultiply(color: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(color.rgb * color.a, color.a);
}

fn composite_over(source: vec4<f32>, premultiplied_dest: vec4<f32>) -> vec4<f32> {
    return premultiply(source) + premultiplied_dest * (1.0 - source.a);
}

@compute @workgroup_size(8, 8, 1)
fn render_line_background(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(background_texture);
    if (id.x >= size.x || id.y >= size.y) {
        return;
    }

    var color = premultiply(background.background_color);
    let world = vec2<f32>(
        f32(background.origin_x) + f32(id.x),
        f32(background.origin_y) + f32(id.y),
    );
    let spacing = max(background.spacing, 1.0);
    let nearest_line = round(world / spacing) * spacing;
    if (min(abs(world.x - nearest_line.x), abs(world.y - nearest_line.y)) <= background.half_width) {
        color = composite_over(background.line_color, color);
    }

    textureStore(background_texture, vec2<i32>(i32(id.x), i32(id.y)), color);
}
