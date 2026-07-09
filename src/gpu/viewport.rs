use crate::canvas::StrokeTile;
use crate::tile::TILE_SIZE;

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

use super::error::GpuError;
use super::tile_store::{GpuTileStore, TILE_FORMAT};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Viewport {
    pub origin_x: i32,
    pub origin_y: i32,
    pub width: u32,
    pub height: u32,
}

pub struct ViewportRenderTarget {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    width: u32,
    height: u32,
}

pub struct ViewportRenderer {
    bind_group_layout: wgpu::BindGroupLayout,
    pipeline: wgpu::ComputePipeline,
    target: Option<ViewportRenderTarget>,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
struct ViewportTileDrawInfo {
    dest_x: i32,
    dest_y: i32,
    layer_index: u32,
    _padding: u32,
}

impl ViewportRenderTarget {
    fn new(device: &wgpu::Device, width: u32, height: u32) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("canvas viewport texture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TILE_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::STORAGE_BINDING
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor {
            label: Some("canvas viewport texture view"),
            ..Default::default()
        });

        Self {
            texture,
            view,
            width,
            height,
        }
    }

    pub fn texture(&self) -> &wgpu::Texture {
        &self.texture
    }

    pub fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }
}

impl ViewportRenderer {
    pub fn new(device: &wgpu::Device) -> Self {
        let bind_group_layout = create_viewport_bind_group_layout(device);
        let pipeline = create_viewport_pipeline(device, &bind_group_layout);

        Self {
            bind_group_layout,
            pipeline,
            target: None,
        }
    }

    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        tile_store: &GpuTileStore,
        viewport: Viewport,
        visible_tiles: &[StrokeTile],
    ) -> Result<&ViewportRenderTarget, GpuError> {
        self.ensure_target(device, viewport.width.max(1), viewport.height.max(1));
        let target = self.target.as_ref().expect("viewport target exists");

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("canvas viewport render encoder"),
        });

        {
            let _clear_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("canvas viewport clear pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target.view(),
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.12549,
                            g: 0.12941,
                            b: 0.14118,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
        }

        for page in tile_store.pages() {
            let page_tiles: Vec<ViewportTileDrawInfo> = visible_tiles
                .iter()
                .copied()
                .filter(|tile| tile.slot.page_index == page.page_index)
                .map(|tile| ViewportTileDrawInfo {
                    dest_x: tile.origin_world_pixel.0 - viewport.origin_x,
                    dest_y: tile.origin_world_pixel.1 - viewport.origin_y,
                    layer_index: tile.slot.layer_index,
                    _padding: 0,
                })
                .collect();

            if page_tiles.is_empty() {
                continue;
            }

            let tile_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("canvas viewport tile draw info buffer"),
                contents: bytemuck::cast_slice(&page_tiles),
                usage: wgpu::BufferUsages::STORAGE,
            });
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("canvas viewport bind group"),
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
                        resource: wgpu::BindingResource::TextureView(target.view()),
                    },
                ],
            });

            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("canvas viewport compute pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(
                TILE_SIZE as u32 / 8,
                TILE_SIZE as u32 / 8,
                page_tiles.len() as u32,
            );
        }

        queue.submit(Some(encoder.finish()));

        Ok(self.target.as_ref().expect("viewport target exists"))
    }

    pub fn target(&self) -> Option<&ViewportRenderTarget> {
        self.target.as_ref()
    }

    fn ensure_target(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        let needs_new_target = self
            .target
            .as_ref()
            .map(|target| target.width() != width || target.height() != height)
            .unwrap_or(true);

        if needs_new_target {
            self.target = Some(ViewportRenderTarget::new(device, width, height));
        }
    }
}

fn create_viewport_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("canvas viewport bind group layout"),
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
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2Array,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::StorageTexture {
                    access: wgpu::StorageTextureAccess::WriteOnly,
                    format: TILE_FORMAT,
                    view_dimension: wgpu::TextureViewDimension::D2,
                },
                count: None,
            },
        ],
    })
}

fn create_viewport_pipeline(
    device: &wgpu::Device,
    bind_group_layout: &wgpu::BindGroupLayout,
) -> wgpu::ComputePipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("canvas viewport shader"),
        source: wgpu::ShaderSource::Wgsl(include_str!("viewport.wgsl").into()),
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("canvas viewport pipeline layout"),
        bind_group_layouts: &[bind_group_layout],
        push_constant_ranges: &[],
    });

    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("canvas viewport pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: "render_viewport_tile",
        compilation_options: wgpu::PipelineCompilationOptions::default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewport_tile_draw_info_has_stable_gpu_layout() {
        assert_eq!(std::mem::size_of::<ViewportTileDrawInfo>(), 16);
    }
}
