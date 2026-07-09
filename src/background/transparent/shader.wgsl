@group(0) @binding(0)
var background_texture: texture_storage_2d<rgba8unorm, write>;

@compute @workgroup_size(8, 8, 1)
fn render_transparent_background(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(background_texture);
    if (id.x >= size.x || id.y >= size.y) {
        return;
    }

    textureStore(background_texture, vec2<i32>(i32(id.x), i32(id.y)), vec4<f32>(0.0, 0.0, 0.0, 0.0));
}
