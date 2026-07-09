mod gpu;

pub use gpu::{GpuLineBackground, LineBackgroundGpu};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineBackground {
    pub background_color: [f32; 4],
    pub line_color: [f32; 4],
    pub spacing: f32,
    pub width: f32,
}
