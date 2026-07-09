use crate::gpu::{Viewport, ViewportRenderTarget};

use super::{
    CanvasBackground, DottedBackgroundGpu, LineBackgroundGpu, SolidBackgroundGpu,
    TransparentBackgroundGpu,
};

pub struct GpuBackgroundRenderer {
    transparent: TransparentBackgroundGpu,
    solid: SolidBackgroundGpu,
    dotted: DottedBackgroundGpu,
    lines: LineBackgroundGpu,
}

impl GpuBackgroundRenderer {
    pub fn new(device: &wgpu::Device) -> Self {
        Self {
            transparent: TransparentBackgroundGpu::new(device),
            solid: SolidBackgroundGpu::new(device),
            dotted: DottedBackgroundGpu::new(device),
            lines: LineBackgroundGpu::new(device),
        }
    }

    pub fn render(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        viewport: Viewport,
        background: CanvasBackground,
        target: &ViewportRenderTarget,
    ) {
        match background {
            CanvasBackground::Transparent => self.transparent.render(device, encoder, target),
            CanvasBackground::Solid(background) => {
                self.solid.render(device, encoder, background, target)
            }
            CanvasBackground::Dotted(background) => self
                .dotted
                .render(device, encoder, viewport, background, target),
            CanvasBackground::Lines(background) => self
                .lines
                .render(device, encoder, viewport, background, target),
        }
    }
}
