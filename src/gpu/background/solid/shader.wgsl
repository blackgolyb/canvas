struct SolidBackground {
    color: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> background: SolidBackground;

@group(0) @binding(1)
var background_texture: texture_storage_2d<rgba8unorm, write>;

fn premultiply(color: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(color.rgb * color.a, color.a);
}

@compute @workgroup_size(8, 8, 1)
fn render_solid_background(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(background_texture);
    if (id.x >= size.x || id.y >= size.y) {
        return;
    }

    textureStore(background_texture, vec2<i32>(i32(id.x), i32(id.y)), premultiply(background.color));
}
