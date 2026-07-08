use std::sync::mpsc;

use crate::tile::{TileSlot, TILE_SIZE};

use super::error::GpuError;
use super::tile_store::GpuTileStore;

pub fn read_tile_rgba8(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    tile_store: &GpuTileStore,
    slot: Option<TileSlot>,
) -> Result<Option<Vec<u8>>, GpuError> {
    let Some(slot) = slot else {
        return Ok(None);
    };
    let Some(page) = tile_store.page(slot.page_index) else {
        return Ok(None);
    };

    let bytes_per_pixel = 4u32;
    let bytes_per_row = TILE_SIZE as u32 * bytes_per_pixel;
    let buffer_size = bytes_per_row as u64 * TILE_SIZE as u64;
    let readback_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("tile readback buffer"),
        size: buffer_size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("tile readback encoder"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::ImageCopyTexture {
            texture: &page.texture,
            mip_level: 0,
            origin: wgpu::Origin3d {
                x: 0,
                y: 0,
                z: slot.layer_index,
            },
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::ImageCopyBuffer {
            buffer: &readback_buffer,
            layout: wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(TILE_SIZE as u32),
            },
        },
        wgpu::Extent3d {
            width: TILE_SIZE as u32,
            height: TILE_SIZE as u32,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));

    let slice = readback_buffer.slice(..);
    let (sender, receiver) = mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = sender.send(result);
    });
    device.poll(wgpu::Maintain::Wait);
    receiver
        .recv()
        .map_err(|_| GpuError::BufferMapChannelClosed)?
        .map_err(GpuError::BufferMap)?;

    let data = slice.get_mapped_range().to_vec();
    readback_buffer.unmap();

    Ok(Some(data))
}
