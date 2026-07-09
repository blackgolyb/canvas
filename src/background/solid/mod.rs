mod gpu;

pub use gpu::{GpuSolidBackground, SolidBackgroundGpu};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolidBackground {
    pub color: [f32; 4],
}
