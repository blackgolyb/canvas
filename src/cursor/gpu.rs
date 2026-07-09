use crate::cursor::CanvasCursor;
use crate::gpu::ViewportRenderTarget;

use super::{InvertedRingCursorGpu, SolidCircleCursorGpu};

pub struct GpuCursorRenderer {
    solid_circle: SolidCircleCursorGpu,
    inverted_ring: InvertedRingCursorGpu,
}

impl GpuCursorRenderer {
    pub fn new(device: &wgpu::Device) -> Self {
        Self {
            solid_circle: SolidCircleCursorGpu::new(device),
            inverted_ring: InvertedRingCursorGpu::new(device),
        }
    }

    pub fn render(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        cursor: CanvasCursor,
        target: &ViewportRenderTarget,
    ) {
        match cursor {
            CanvasCursor::Hidden => {}
            CanvasCursor::SolidCircle(cursor) => {
                self.solid_circle.render(device, encoder, cursor, target)
            }
            CanvasCursor::InvertedRing(cursor) => {
                self.inverted_ring.render(device, encoder, cursor, target)
            }
        }
    }
}
