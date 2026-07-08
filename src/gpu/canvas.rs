use crate::canvas::CanvasCore;
use crate::tile::TileCoord;

use super::brush_renderer::GpuBrushRenderer;
use super::context;
use super::error::GpuError;
use super::readback;
use super::tile_store::GpuTileStore;

pub struct GpuCanvasCore {
    canvas: CanvasCore,
    device: wgpu::Device,
    queue: wgpu::Queue,
    tile_store: GpuTileStore,
}

impl GpuCanvasCore {
    pub async fn new() -> Result<Self, GpuError> {
        let (device, queue) = context::request_device().await?;

        Ok(Self {
            canvas: CanvasCore::new(),
            device,
            queue,
            tile_store: GpuTileStore::new(),
        })
    }

    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    pub fn tile_count(&self) -> usize {
        self.canvas.tile_count()
    }

    pub fn gpu_page_count(&self) -> usize {
        self.tile_store.page_count()
    }

    pub fn read_tile_rgba8(&self, coord: TileCoord) -> Result<Option<Vec<u8>>, GpuError> {
        readback::read_tile_rgba8(
            &self.device,
            &self.queue,
            &self.tile_store,
            self.canvas.tile_slot(coord),
        )
    }

    pub fn draw_brush<R>(&mut self, renderer: &R, command: R::Command) -> Result<(), GpuError>
    where
        R: GpuBrushRenderer,
    {
        let stroke_tiles = self.canvas.reserve_tiles_for_brush(&command);
        let Some(max_page_index) = stroke_tiles.iter().map(|tile| tile.slot.page_index).max()
        else {
            return Ok(());
        };

        self.tile_store
            .ensure_pages_through(&self.device, max_page_index);

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("brush draw encoder"),
            });

        renderer.draw(
            &self.device,
            &mut encoder,
            &self.tile_store,
            command,
            &stroke_tiles,
        )?;

        self.queue.submit(Some(encoder.finish()));
        Ok(())
    }
}
