mod gpu;

pub use gpu::{DottedBackgroundGpu, GpuDottedBackground};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DottedBackground {
    pub background_color: [f32; 4],
    pub dot_color: [f32; 4],
    pub spacing: f32,
    pub radius: f32,
}
