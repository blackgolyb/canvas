pub mod dotted;
pub mod gpu;
pub mod lines;
pub mod solid;
pub mod transparent;

pub use dotted::{DottedBackground, DottedBackgroundGpu, GpuDottedBackground};
pub use gpu::GpuBackgroundRenderer;
pub use lines::{GpuLineBackground, LineBackground, LineBackgroundGpu};
pub use solid::{GpuSolidBackground, SolidBackground, SolidBackgroundGpu};
pub use transparent::TransparentBackgroundGpu;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CanvasBackground {
    Transparent,
    Solid(SolidBackground),
    Dotted(DottedBackground),
    Lines(LineBackground),
}

impl Default for CanvasBackground {
    fn default() -> Self {
        Self::Transparent
    }
}
