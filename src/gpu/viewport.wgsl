struct ViewportTileDrawInfo {
    dest_x: i32,
    dest_y: i32,
    layer_index: u32,
    _padding: u32,
};

@group(0) @binding(0)
var<storage, read> tiles: array<ViewportTileDrawInfo>;

@group(0) @binding(1)
var tile_texture: texture_2d_array<f32>;

@group(0) @binding(2)
var viewport_texture: texture_storage_2d<rgba8unorm, write>;

const BACKGROUND: vec3<f32> = vec3<f32>(0.12549, 0.12941, 0.14118);

@compute @workgroup_size(8, 8, 1)
fn render_viewport_tile(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= 128u || id.y >= 128u) {
        return;
    }

    let tile = tiles[id.z];
    let dest = vec2<i32>(tile.dest_x + i32(id.x), tile.dest_y + i32(id.y));
    let viewport_size = textureDimensions(viewport_texture);
    if (dest.x < 0 || dest.y < 0 || dest.x >= i32(viewport_size.x) || dest.y >= i32(viewport_size.y)) {
        return;
    }

    let src = textureLoad(
        tile_texture,
        vec2<i32>(i32(id.x), i32(id.y)),
        i32(tile.layer_index),
        0,
    );
    let out_color = vec4<f32>(src.rgb + BACKGROUND * (1.0 - src.a), 1.0);
    textureStore(viewport_texture, dest, out_color);
}
