use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

use crate::gpu::{ViewportRenderTarget, TILE_FORMAT};

use super::InvertedRingCursor;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct GpuInvertedRingCursor {
    pub center: [f32; 2],
    pub radius: f32,
    pub half_width: f32,
}

pub struct InvertedRingCursorGpu {
    bind_group_layout: wgpu::BindGroupLayout,
    pipeline: wgpu::ComputePipeline,
}

impl InvertedRingCursorGpu {
    pub fn new(device: &wgpu::Device) -> Self {
        let bind_group_layout = create_inverted_ring_cursor_bind_group_layout(device);
        let pipeline = create_inverted_ring_cursor_pipeline(device, &bind_group_layout);

        Self {
            bind_group_layout,
            pipeline,
        }
    }

    pub fn render(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        cursor: InvertedRingCursor,
        target: &ViewportRenderTarget,
    ) {
        let gpu_cursor = GpuInvertedRingCursor::from(cursor);
        let cursor_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("inverted ring cursor uniform buffer"),
            contents: bytemuck::bytes_of(&gpu_cursor),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("inverted ring cursor bind group"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: cursor_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(target.view()),
                },
            ],
        });

        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("inverted ring cursor compute pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(target.width().div_ceil(8), target.height().div_ceil(8), 1);
    }
}

impl From<InvertedRingCursor> for GpuInvertedRingCursor {
    fn from(cursor: InvertedRingCursor) -> Self {
        Self {
            center: cursor.center,
            radius: cursor.radius.max(0.0),
            half_width: (cursor.border_width.max(1.0) * 0.5).max(0.5),
        }
    }
}

fn create_inverted_ring_cursor_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("inverted ring cursor bind group layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::StorageTexture {
                    access: wgpu::StorageTextureAccess::ReadWrite,
                    format: TILE_FORMAT,
                    view_dimension: wgpu::TextureViewDimension::D2,
                },
                count: None,
            },
        ],
    })
}

fn create_inverted_ring_cursor_pipeline(
    device: &wgpu::Device,
    bind_group_layout: &wgpu::BindGroupLayout,
) -> wgpu::ComputePipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("inverted ring cursor shader"),
        source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("inverted ring cursor pipeline layout"),
        bind_group_layouts: &[bind_group_layout],
        push_constant_ranges: &[],
    });

    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("inverted ring cursor pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: "render_inverted_ring_cursor",
        compilation_options: wgpu::PipelineCompilationOptions::default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_inverted_ring_cursor_has_stable_gpu_layout() {
        assert_eq!(std::mem::size_of::<GpuInvertedRingCursor>(), 16);
    }
}
