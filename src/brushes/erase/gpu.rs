use crate::canvas::StrokeTile;
use crate::gpu::{
    BrushDrawOutput, GpuBrushRenderer, GpuError, GpuTileDrawInfo, GpuTileStore, TILE_FORMAT,
};
use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

use super::brush::EraseBrushStroke;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct GpuEraseBrushStroke {
    pub start: [f32; 2],
    pub end: [f32; 2],
    pub radius: [f32; 2],
    pub strength: f32,
    pub _padding: f32,
}

pub struct EraseBrushResources {
    pub stroke_buffer: wgpu::Buffer,
    pub tile_buffer: wgpu::Buffer,
    pub tile_count: u32,
}

pub struct EraseBrushGpu {
    bind_group_layout: wgpu::BindGroupLayout,
    pipeline: wgpu::ComputePipeline,
}

impl EraseBrushGpu {
    pub fn new(device: &wgpu::Device) -> Self {
        let bind_group_layout = create_erase_brush_bind_group_layout(device);
        let pipeline = create_erase_brush_pipeline(device, &bind_group_layout);

        Self {
            bind_group_layout,
            pipeline,
        }
    }
}

impl From<EraseBrushStroke> for GpuEraseBrushStroke {
    fn from(stroke: EraseBrushStroke) -> Self {
        Self {
            start: [stroke.path.start.x, stroke.path.start.y],
            end: [stroke.path.end.x, stroke.path.end.y],
            radius: [stroke.start_radius, stroke.end_radius],
            strength: stroke.strength,
            _padding: 0.0,
        }
    }
}

impl EraseBrushResources {
    pub fn new(device: &wgpu::Device, stroke: EraseBrushStroke, tiles: &[StrokeTile]) -> Self {
        let gpu_stroke = GpuEraseBrushStroke::from(stroke);
        let gpu_tiles: Vec<GpuTileDrawInfo> =
            tiles.iter().copied().map(GpuTileDrawInfo::from).collect();

        let stroke_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("erase brush stroke buffer"),
            contents: bytemuck::bytes_of(&gpu_stroke),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        });
        let tile_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("erase brush tile draw info buffer"),
            contents: bytemuck::cast_slice(&gpu_tiles),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        });

        Self {
            stroke_buffer,
            tile_buffer,
            tile_count: tiles.len() as u32,
        }
    }
}

impl GpuBrushRenderer for EraseBrushGpu {
    type Command = EraseBrushStroke;

    fn draw(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        tile_store: &GpuTileStore,
        command: Self::Command,
        tiles: &[StrokeTile],
    ) -> Result<BrushDrawOutput, GpuError> {
        for page in tile_store.pages() {
            let page_tiles: Vec<StrokeTile> = tiles
                .iter()
                .copied()
                .filter(|tile| tile.slot.page_index == page.page_index)
                .collect();

            if page_tiles.is_empty() {
                continue;
            }

            let resources = EraseBrushResources::new(device, command, &page_tiles);
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("erase brush bind group"),
                layout: &self.bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: resources.stroke_buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: resources.tile_buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(&page.view),
                    },
                ],
            });

            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("erase brush compute pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(16, 16, resources.tile_count);
        }

        Ok(BrushDrawOutput::check_affected_tiles())
    }
}

fn create_erase_brush_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("erase brush bind group layout"),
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
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::StorageTexture {
                    access: wgpu::StorageTextureAccess::ReadWrite,
                    format: TILE_FORMAT,
                    view_dimension: wgpu::TextureViewDimension::D2Array,
                },
                count: None,
            },
        ],
    })
}

fn create_erase_brush_pipeline(
    device: &wgpu::Device,
    erase_brush_bind_group_layout: &wgpu::BindGroupLayout,
) -> wgpu::ComputePipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("erase brush shader"),
        source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("erase brush pipeline layout"),
        bind_group_layouts: &[erase_brush_bind_group_layout],
        push_constant_ranges: &[],
    });

    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("erase brush pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: "erase_brush_stroke",
        compilation_options: wgpu::PipelineCompilationOptions::default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brush::{Point, StrokePath};
    use crate::brushes::circle::{CircleBrushGpu, CircleBrushStroke};
    use crate::gpu::GpuCanvasCore;

    #[test]
    fn converts_stroke_to_gpu_layout() {
        let stroke = EraseBrushStroke {
            path: StrokePath {
                start: Point { x: 0.0, y: 1.0 },
                end: Point { x: 2.0, y: 3.0 },
            },
            start_radius: 4.0,
            end_radius: 5.0,
            strength: 0.75,
        };

        assert_eq!(
            GpuEraseBrushStroke::from(stroke),
            GpuEraseBrushStroke {
                start: [0.0, 1.0],
                end: [2.0, 3.0],
                radius: [4.0, 5.0],
                strength: 0.75,
                _padding: 0.0,
            }
        );
    }

    #[test]
    #[ignore = "requires a local GPU adapter with Rgba8Unorm read/write storage texture support"]
    fn draw_erase_draw_reuses_one_gpu_tile_slot() {
        pollster::block_on(async {
            let mut canvas = GpuCanvasCore::new().await.unwrap();
            let circle_brush = CircleBrushGpu::new(canvas.device());
            let erase_brush = EraseBrushGpu::new(canvas.device());

            let first_draw = CircleBrushStroke {
                path: StrokePath {
                    start: Point { x: 64.0, y: 64.0 },
                    end: Point { x: 64.0, y: 64.0 },
                },
                start_radius: 10.0,
                end_radius: 10.0,
                color: [1.0, 0.0, 0.0, 1.0],
            };
            canvas.draw_brush(&circle_brush, first_draw).unwrap();

            assert_eq!(canvas.tile_count(), 1);
            assert_eq!(canvas.allocated_slot_count(), 1);
            assert_eq!(canvas.free_slot_count(), 0);

            let erase = EraseBrushStroke {
                path: StrokePath {
                    start: Point { x: 64.0, y: 64.0 },
                    end: Point { x: 64.0, y: 64.0 },
                },
                start_radius: 20.0,
                end_radius: 20.0,
                strength: 1.0,
            };
            canvas.draw_brush(&erase_brush, erase).unwrap();

            assert_eq!(canvas.tile_count(), 0);
            assert_eq!(canvas.allocated_slot_count(), 1);
            assert_eq!(canvas.free_slot_count(), 1);

            let second_draw = CircleBrushStroke {
                path: StrokePath {
                    start: Point { x: 320.0, y: 64.0 },
                    end: Point { x: 320.0, y: 64.0 },
                },
                start_radius: 10.0,
                end_radius: 10.0,
                color: [0.0, 0.0, 1.0, 1.0],
            };
            canvas.draw_brush(&circle_brush, second_draw).unwrap();

            assert_eq!(canvas.tile_count(), 1);
            assert_eq!(canvas.allocated_slot_count(), 1);
            assert_eq!(canvas.free_slot_count(), 0);
        });
    }
}
