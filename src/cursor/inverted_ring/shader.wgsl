struct InvertedRingCursor {
    center: vec2<f32>,
    radius: f32,
    half_width: f32,
};

@group(0) @binding(0)
var<uniform> cursor: InvertedRingCursor;

@group(0) @binding(1)
var viewport_texture: texture_storage_2d<rgba8unorm, read_write>;

@compute @workgroup_size(8, 8, 1)
fn render_inverted_ring_cursor(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(viewport_texture);
    if (id.x >= size.x || id.y >= size.y) {
        return;
    }

    let pixel = vec2<f32>(f32(id.x) + 0.5, f32(id.y) + 0.5);
    let ring_distance = abs(distance(pixel, cursor.center) - cursor.radius);
    if (ring_distance > cursor.half_width) {
        return;
    }

    let dest = textureLoad(viewport_texture, vec2<i32>(i32(id.x), i32(id.y)));
    textureStore(viewport_texture, vec2<i32>(i32(id.x), i32(id.y)), vec4<f32>(1.0 - dest.rgb, 1.0));
}
