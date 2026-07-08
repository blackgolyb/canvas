use std::sync::mpsc;

use crate::canvas::StrokeTile;

use super::error::GpuError;
use super::tile_store::{GpuTileDrawInfo, GpuTileStore, TILE_FORMAT};
use wgpu::util::DeviceExt;

pub struct TileReclaimGpu {
    bind_group_layout: wgpu::BindGroupLayout,
    pipeline: wgpu::ComputePipeline,
}

impl TileReclaimGpu {
    pub fn new(device: &wgpu::Device) -> Self {
        let bind_group_layout = create_bind_group_layout(device);
        let pipeline = create_pipeline(device, &bind_group_layout);

        Self {
            bind_group_layout,
            pipeline,
        }
    }

    pub fn empty_tiles(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        tile_store: &GpuTileStore,
        tiles: &[StrokeTile],
    ) -> Result<Vec<StrokeTile>, GpuError> {
        let mut empty_tiles = Vec::new();

        for page in tile_store.pages() {
            let page_tiles: Vec<StrokeTile> = tiles
                .iter()
                .copied()
                .filter(|tile| tile.slot.page_index == page.page_index)
                .collect();

            if page_tiles.is_empty() {
                continue;
            }

            let gpu_tiles: Vec<GpuTileDrawInfo> = page_tiles
                .iter()
                .copied()
                .map(GpuTileDrawInfo::from)
                .collect();
            let tile_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("tile reclaim draw info buffer"),
                contents: bytemuck::cast_slice(&gpu_tiles),
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            });

            let occupancy_size = page_tiles.len() as u64 * std::mem::size_of::<u32>() as u64;
            let occupancy_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("tile occupancy buffer"),
                size: occupancy_size,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            });
            let readback_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("tile occupancy readback buffer"),
                size: occupancy_size,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });

            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("tile reclaim bind group"),
                layout: &self.bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: tile_buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&page.view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: occupancy_buffer.as_entire_binding(),
                    },
                ],
            });

            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("tile reclaim encoder"),
            });
            {
                let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                    label: Some("tile reclaim compute pass"),
                    timestamp_writes: None,
                });
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &bind_group, &[]);
                pass.dispatch_workgroups(page_tiles.len() as u32, 1, 1);
            }
            encoder.copy_buffer_to_buffer(
                &occupancy_buffer,
                0,
                &readback_buffer,
                0,
                occupancy_size,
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

            let mapped = slice.get_mapped_range();
            let occupancy: &[u32] = bytemuck::cast_slice(&mapped);
            for (tile, occupied) in page_tiles.iter().copied().zip(occupancy.iter().copied()) {
                if occupied == 0 {
                    empty_tiles.push(tile);
                }
            }
            drop(mapped);
            readback_buffer.unmap();
        }

        Ok(empty_tiles)
    }
}

fn create_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("tile reclaim bind group layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::StorageTexture {
                    access: wgpu::StorageTextureAccess::ReadOnly,
                    format: TILE_FORMAT,
                    view_dimension: wgpu::TextureViewDimension::D2Array,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: false },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
        ],
    })
}

fn create_pipeline(
    device: &wgpu::Device,
    bind_group_layout: &wgpu::BindGroupLayout,
) -> wgpu::ComputePipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("tile reclaim shader"),
        source: wgpu::ShaderSource::Wgsl(include_str!("tile_reclaim.wgsl").into()),
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("tile reclaim pipeline layout"),
        bind_group_layouts: &[bind_group_layout],
        push_constant_ranges: &[],
    });

    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("tile reclaim pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: "check_tile_occupancy",
        compilation_options: wgpu::PipelineCompilationOptions::default(),
    })
}
