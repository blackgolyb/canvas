use crate::brush::BrushCommand;
use crate::canvas::StrokeTile;

use super::error::GpuError;
use super::tile_store::GpuTileStore;

pub trait GpuBrushRenderer {
    type Command: BrushCommand + Copy;

    fn draw(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        tile_store: &GpuTileStore,
        command: Self::Command,
        tiles: &[StrokeTile],
    ) -> Result<(), GpuError>;
}
