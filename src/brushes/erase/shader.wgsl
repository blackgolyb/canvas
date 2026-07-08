struct EraseBrushStroke {
    start: vec2<f32>,
    end: vec2<f32>,
    radius: vec2<f32>,
    strength: f32,
    _padding: f32,
};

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
var<storage, read> stroke: EraseBrushStroke;

@group(0) @binding(1)
var<storage, read> tiles: array<TileDrawInfo>;

@group(0) @binding(2)
var tile_texture: texture_storage_2d_array<rgba8unorm, read_write>;

@compute @workgroup_size(8, 8, 1)
fn erase_brush_stroke(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= 128u || id.y >= 128u) {
        return;
    }

    let tile = tiles[id.z];
    let pixel = vec2<f32>(
        f32(tile.origin_x) + f32(id.x) + 0.5,
        f32(tile.origin_y) + f32(id.y) + 0.5,
    );

    let segment = stroke.end - stroke.start;
    let segment_len2 = dot(segment, segment);
    let projected = dot(pixel - stroke.start, segment) / max(segment_len2, 0.000001);
    let t = select(0.0, clamp(projected, 0.0, 1.0), segment_len2 > 0.000001);
    let closest = stroke.start + segment * t;
    let radius = mix(stroke.radius.x, stroke.radius.y, t);
    let distance = length(pixel - closest);

    if (distance > radius + 0.5) {
        return;
    }

    let coverage = clamp(radius + 0.5 - distance, 0.0, 1.0);
    let erase_amount = clamp(coverage * stroke.strength, 0.0, 1.0);
    let dst = textureLoad(
        tile_texture,
        vec2<i32>(i32(id.x), i32(id.y)),
        i32(tile.layer_index),
    );
    let remaining_alpha = dst.a * (1.0 - erase_amount);
    let scale = select(0.0, remaining_alpha / dst.a, dst.a > 0.000001);
    let out_color = vec4<f32>(dst.rgb * scale, remaining_alpha);

    textureStore(
        tile_texture,
        vec2<i32>(i32(id.x), i32(id.y)),
        i32(tile.layer_index),
        out_color,
    );
}
