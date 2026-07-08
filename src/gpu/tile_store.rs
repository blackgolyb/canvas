use crate::canvas::StrokeTile;
use crate::tile::{TILE_LAYERS_PER_PAGE, TILE_SIZE};
use bytemuck::{Pod, Zeroable};

pub const TILE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub struct GpuTileDrawInfo {
    pub tile_x: i32,
    pub tile_y: i32,
    pub origin_x: i32,
    pub origin_y: i32,
    pub page_index: u32,
    pub layer_index: u32,
    pub _padding: [u32; 2],
}

pub struct GpuTilePage {
    pub page_index: u32,
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
}

#[derive(Default)]
pub struct GpuTileStore {
    pages: Vec<GpuTilePage>,
}

impl From<StrokeTile> for GpuTileDrawInfo {
    fn from(tile: StrokeTile) -> Self {
        Self {
            tile_x: tile.coord.x,
            tile_y: tile.coord.y,
            origin_x: tile.origin_world_pixel.0,
            origin_y: tile.origin_world_pixel.1,
            page_index: tile.slot.page_index,
            layer_index: tile.slot.layer_index,
            _padding: [0, 0],
        }
    }
}

impl GpuTilePage {
    pub fn new(device: &wgpu::Device, page_index: u32) -> Self {
        let label = format!("canvas tile page {page_index}");
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(&label),
            size: wgpu::Extent3d {
                width: TILE_SIZE as u32,
                height: TILE_SIZE as u32,
                depth_or_array_layers: TILE_LAYERS_PER_PAGE,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TILE_FORMAT,
            usage: wgpu::TextureUsages::STORAGE_BINDING
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor {
            label: Some(&label),
            format: Some(TILE_FORMAT),
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            aspect: wgpu::TextureAspect::All,
            base_mip_level: 0,
            mip_level_count: Some(1),
            base_array_layer: 0,
            array_layer_count: Some(TILE_LAYERS_PER_PAGE),
        });

        Self {
            page_index,
            texture,
            view,
        }
    }
}

impl GpuTileStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    pub fn pages(&self) -> &[GpuTilePage] {
        &self.pages
    }

    pub fn page(&self, page_index: u32) -> Option<&GpuTilePage> {
        self.pages.get(page_index as usize)
    }

    pub fn ensure_pages_through(&mut self, device: &wgpu::Device, page_index: u32) {
        while self.pages.len() <= page_index as usize {
            let next_page = self.pages.len() as u32;
            self.pages.push(GpuTilePage::new(device, next_page));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::{TileCoord, TileSlot};

    #[test]
    fn converts_stroke_tile_to_gpu_draw_info() {
        let tile = StrokeTile {
            coord: TileCoord { x: -1, y: 2 },
            slot: TileSlot {
                page_index: 3,
                layer_index: 4,
            },
            origin_world_pixel: (-128, 256),
        };

        assert_eq!(
            GpuTileDrawInfo::from(tile),
            GpuTileDrawInfo {
                tile_x: -1,
                tile_y: 2,
                origin_x: -128,
                origin_y: 256,
                page_index: 3,
                layer_index: 4,
                _padding: [0, 0],
            }
        );
    }
}
