use canvas_core::{
    CircleBrushGpu, CircleBrushStroke, EraseBrushGpu, EraseBrushStroke, GpuCanvasCore, Point,
    StrokePath, TileCoord, TILE_SIZE,
};
use image::{ImageBuffer, Rgba};
use std::error::Error;
use std::fs;
use std::path::Path;

const TILE_MIN_X: i32 = -1;
const TILE_MAX_X: i32 = 3;
const TILE_MIN_Y: i32 = -1;
const TILE_MAX_Y: i32 = 2;

fn main() -> Result<(), Box<dyn Error>> {
    pollster::block_on(run())
}

async fn run() -> Result<(), Box<dyn Error>> {
    let mut canvas = GpuCanvasCore::new().await?;
    let circle_brush = CircleBrushGpu::new(canvas.device());
    let erase_brush = EraseBrushGpu::new(canvas.device());

    for stroke in demo_strokes() {
        canvas.draw_brush(&circle_brush, stroke)?;
    }

    for stroke in demo_erases() {
        canvas.draw_brush(&erase_brush, stroke)?;
    }

    let output_path = Path::new("output/brush_strokes.png");
    fs::create_dir_all(output_path.parent().unwrap())?;

    let image = render_tiles_to_image(&canvas)?;
    image.save(output_path)?;

    println!("wrote {}", output_path.display());
    Ok(())
}

fn demo_erases() -> Vec<EraseBrushStroke> {
    vec![
        EraseBrushStroke {
            path: StrokePath {
                start: Point { x: -40.0, y: 42.0 },
                end: Point { x: 370.0, y: 210.0 },
            },
            start_radius: 18.0,
            end_radius: 32.0,
            strength: 0.75,
        },
        EraseBrushStroke {
            path: StrokePath {
                start: Point { x: 145.0, y: -48.0 },
                end: Point { x: 168.0, y: 324.0 },
            },
            start_radius: 24.0,
            end_radius: 24.0,
            strength: 0.9,
        },
    ]
}

fn demo_strokes() -> Vec<CircleBrushStroke> {
    vec![
        CircleBrushStroke {
            path: StrokePath {
                start: Point { x: 0.0, y: 0.0 },
                end: Point { x: 243.0, y: 34.0 },
            },
            start_radius: 10.0,
            end_radius: 34.0,
            color: [1.0, 0.08, 0.04, 0.88],
        },
        CircleBrushStroke {
            path: StrokePath {
                start: Point { x: -88.0, y: 170.0 },
                end: Point { x: 430.0, y: -40.0 },
            },
            start_radius: 22.0,
            end_radius: 14.0,
            color: [0.05, 0.35, 1.0, 0.72],
        },
        CircleBrushStroke {
            path: StrokePath {
                start: Point { x: 82.0, y: -86.0 },
                end: Point { x: 260.0, y: 315.0 },
            },
            start_radius: 8.0,
            end_radius: 28.0,
            color: [0.1, 0.9, 0.28, 0.65],
        },
        CircleBrushStroke {
            path: StrokePath {
                start: Point { x: 390.0, y: 286.0 },
                end: Point { x: -94.0, y: -72.0 },
            },
            start_radius: 18.0,
            end_radius: 18.0,
            color: [1.0, 0.82, 0.08, 0.76],
        },
    ]
}

fn render_tiles_to_image(
    canvas: &GpuCanvasCore,
) -> Result<ImageBuffer<Rgba<u8>, Vec<u8>>, Box<dyn Error>> {
    let tile_size = TILE_SIZE as u32;
    let width = (TILE_MAX_X - TILE_MIN_X + 1) as u32 * tile_size;
    let height = (TILE_MAX_Y - TILE_MIN_Y + 1) as u32 * tile_size;
    let mut image = ImageBuffer::from_pixel(width, height, Rgba([0, 0, 0, 0]));

    for tile_y in TILE_MIN_Y..=TILE_MAX_Y {
        for tile_x in TILE_MIN_X..=TILE_MAX_X {
            let coord = TileCoord {
                x: tile_x,
                y: tile_y,
            };
            let Some(tile) = canvas.read_tile_rgba8(coord)? else {
                continue;
            };

            let dst_x = (tile_x - TILE_MIN_X) as u32 * tile_size;
            let dst_y = (tile_y - TILE_MIN_Y) as u32 * tile_size;
            blit_premultiplied_tile_as_transparent_rgba(&mut image, dst_x, dst_y, &tile);
        }
    }

    Ok(image)
}

fn blit_premultiplied_tile_as_transparent_rgba(
    image: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
    dst_x: u32,
    dst_y: u32,
    tile: &[u8],
) {
    let tile_size = TILE_SIZE as u32;

    for local_y in 0..tile_size {
        for local_x in 0..tile_size {
            let offset = ((local_y * tile_size + local_x) * 4) as usize;
            let src = [
                tile[offset] as f32 / 255.0,
                tile[offset + 1] as f32 / 255.0,
                tile[offset + 2] as f32 / 255.0,
                tile[offset + 3] as f32 / 255.0,
            ];
            let color = if src[3] > 0.0 {
                [src[0] / src[3], src[1] / src[3], src[2] / src[3]]
            } else {
                [0.0, 0.0, 0.0]
            };

            image.put_pixel(
                dst_x + local_x,
                dst_y + local_y,
                Rgba([
                    to_u8(color[0]),
                    to_u8(color[1]),
                    to_u8(color[2]),
                    to_u8(src[3]),
                ]),
            );
        }
    }
}

fn to_u8(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}
