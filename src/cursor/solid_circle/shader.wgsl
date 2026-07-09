struct SolidCircleCursor {
    center: vec2<f32>,
    radius: f32,
    _padding: f32,
    color: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> cursor: SolidCircleCursor;

@group(0) @binding(1)
var viewport_texture: texture_storage_2d<rgba8unorm, read_write>;

fn premultiply(color: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(color.rgb * color.a, color.a);
}

@compute @workgroup_size(8, 8, 1)
fn render_solid_circle_cursor(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(viewport_texture);
    if (id.x >= size.x || id.y >= size.y) {
        return;
    }

    let pixel = vec2<f32>(f32(id.x) + 0.5, f32(id.y) + 0.5);
    if (distance(pixel, cursor.center) > cursor.radius) {
        return;
    }

    let source = premultiply(cursor.color);
    let dest = textureLoad(viewport_texture, vec2<i32>(i32(id.x), i32(id.y)));
    textureStore(viewport_texture, vec2<i32>(i32(id.x), i32(id.y)), source + dest * (1.0 - source.a));
}
