use crate::background::CanvasBackground;
use crate::canvas::CanvasCore;
use crate::cursor::{CanvasCursor, GpuCursorRenderer};
use crate::tile::TileCoord;

use super::background::GpuBackgroundRenderer;
use super::brush_renderer::{GpuBrushRenderer, TileReclaimMode};
use super::context;
use super::error::GpuError;
use super::readback;
use super::tile_reclaim::TileReclaimGpu;
use super::tile_store::GpuTileStore;
use super::viewport::{Viewport, ViewportRenderTarget, ViewportRenderer};

pub struct GpuCanvasCore {
    canvas: CanvasCore,
    device: wgpu::Device,
    queue: wgpu::Queue,
    tile_store: GpuTileStore,
    tile_reclaim: TileReclaimGpu,
    background_renderer: GpuBackgroundRenderer,
    cursor_renderer: GpuCursorRenderer,
    viewport_renderer: ViewportRenderer,
}

impl GpuCanvasCore {
    pub async fn new() -> Result<Self, GpuError> {
        let (device, queue) = context::request_device().await?;
        let tile_reclaim = TileReclaimGpu::new(&device);
        let background_renderer = GpuBackgroundRenderer::new(&device);
        let cursor_renderer = GpuCursorRenderer::new(&device);
        let viewport_renderer = ViewportRenderer::new(&device);

        Ok(Self {
            canvas: CanvasCore::new(),
            device,
            queue,
            tile_store: GpuTileStore::new(),
            tile_reclaim,
            background_renderer,
            cursor_renderer,
            viewport_renderer,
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

    pub fn allocated_slot_count(&self) -> u64 {
        self.canvas.allocated_slot_count()
    }

    pub fn free_slot_count(&self) -> usize {
        self.canvas.free_slot_count()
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

        let output = renderer.draw(
            &self.device,
            &mut encoder,
            &self.tile_store,
            command,
            &stroke_tiles,
        )?;

        self.queue.submit(Some(encoder.finish()));

        if output.reclaim_mode == TileReclaimMode::CheckAffectedTiles {
            let empty_tiles = self.tile_reclaim.empty_tiles(
                &self.device,
                &self.queue,
                &self.tile_store,
                &stroke_tiles,
            )?;

            for tile in empty_tiles {
                self.canvas.release_tile(tile.coord);
            }
        }

        Ok(())
    }

    pub fn render_viewport(
        &mut self,
        viewport: Viewport,
        background: CanvasBackground,
        cursor: CanvasCursor,
    ) -> Result<&ViewportRenderTarget, GpuError> {
        self.viewport_renderer.ensure_target(
            &self.device,
            viewport.width.max(1),
            viewport.height.max(1),
        );

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("canvas render viewport encoder"),
            });
        {
            let target = self
                .viewport_renderer
                .target()
                .expect("viewport target exists");
            self.background_renderer.render(
                &self.device,
                &mut encoder,
                viewport,
                background,
                target,
            );
        }

        let visible_tiles = self.canvas.tiles_intersecting_rect(
            viewport.origin_x,
            viewport.origin_y,
            viewport.width,
            viewport.height,
        );

        self.viewport_renderer.render(
            &self.device,
            &mut encoder,
            &self.tile_store,
            viewport,
            &visible_tiles,
        )?;
        {
            let target = self
                .viewport_renderer
                .target()
                .expect("viewport target exists");
            self.cursor_renderer
                .render(&self.device, &mut encoder, cursor, target);
        }
        self.queue.submit(Some(encoder.finish()));

        Ok(self
            .viewport_renderer
            .target()
            .expect("viewport target exists"))
    }

    pub fn viewport_render_target(&self) -> Option<&ViewportRenderTarget> {
        self.viewport_renderer.target()
    }
}
