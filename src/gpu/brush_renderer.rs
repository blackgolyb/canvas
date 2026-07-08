use crate::brush::BrushCommand;
use crate::canvas::StrokeTile;

use super::error::GpuError;
use super::tile_store::GpuTileStore;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileReclaimMode {
    None,
    CheckAffectedTiles,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BrushDrawOutput {
    pub reclaim_mode: TileReclaimMode,
}

impl BrushDrawOutput {
    pub fn keep_tiles() -> Self {
        Self {
            reclaim_mode: TileReclaimMode::None,
        }
    }

    pub fn check_affected_tiles() -> Self {
        Self {
            reclaim_mode: TileReclaimMode::CheckAffectedTiles,
        }
    }
}

pub trait GpuBrushRenderer {
    type Command: BrushCommand + Copy;

    fn draw(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        tile_store: &GpuTileStore,
        command: Self::Command,
        tiles: &[StrokeTile],
    ) -> Result<BrushDrawOutput, GpuError>;
}
