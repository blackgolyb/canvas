struct TileDrawInfo {
    tile_x: i32,
    tile_y: i32,
    origin_x: i32,
    origin_y: i32,
    page_index: u32,
    layer_index: u32,
    _padding: vec2<u32>,
};

@group(0) @binding(0)
var<storage, read> tiles: array<TileDrawInfo>;

@group(0) @binding(1)
var tile_texture: texture_storage_2d_array<rgba8unorm, read>;

@group(0) @binding(2)
var<storage, read_write> occupancy: array<u32>;

@compute @workgroup_size(1, 1, 1)
fn check_tile_occupancy(@builtin(global_invocation_id) id: vec3<u32>) {
    let tile = tiles[id.x];
    var occupied = 0u;

    for (var y = 0i; y < 128i; y = y + 1i) {
        for (var x = 0i; x < 128i; x = x + 1i) {
            let pixel = textureLoad(tile_texture, vec2<i32>(x, y), i32(tile.layer_index));
            if (pixel.a > 0.0) {
                occupied = 1u;
            }
        }
    }

    occupancy[id.x] = occupied;
}
