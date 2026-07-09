pub mod gpu;
pub mod inverted_ring;
pub mod solid_circle;

pub use gpu::GpuCursorRenderer;
pub use inverted_ring::{GpuInvertedRingCursor, InvertedRingCursor, InvertedRingCursorGpu};
pub use solid_circle::{GpuSolidCircleCursor, SolidCircleCursor, SolidCircleCursorGpu};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CanvasCursor {
    Hidden,
    SolidCircle(SolidCircleCursor),
    InvertedRing(InvertedRingCursor),
}

impl Default for CanvasCursor {
    fn default() -> Self {
        Self::Hidden
    }
}
