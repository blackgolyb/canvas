use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

use crate::gpu::{ViewportRenderTarget, TILE_FORMAT};

use super::SolidCircleCursor;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct GpuSolidCircleCursor {
    pub center: [f32; 2],
    pub radius: f32,
    pub _padding: f32,
    pub color: [f32; 4],
}

pub struct SolidCircleCursorGpu {
    bind_group_layout: wgpu::BindGroupLayout,
    pipeline: wgpu::ComputePipeline,
}

impl SolidCircleCursorGpu {
    pub fn new(device: &wgpu::Device) -> Self {
        let bind_group_layout = create_solid_circle_cursor_bind_group_layout(device);
        let pipeline = create_solid_circle_cursor_pipeline(device, &bind_group_layout);

        Self {
            bind_group_layout,
            pipeline,
        }
    }

    pub fn render(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        cursor: SolidCircleCursor,
        target: &ViewportRenderTarget,
    ) {
        let gpu_cursor = GpuSolidCircleCursor::from(cursor);
        let cursor_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("solid circle cursor uniform buffer"),
            contents: bytemuck::bytes_of(&gpu_cursor),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("solid circle cursor bind group"),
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
            label: Some("solid circle cursor compute pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(target.width().div_ceil(8), target.height().div_ceil(8), 1);
    }
}

impl From<SolidCircleCursor> for GpuSolidCircleCursor {
    fn from(cursor: SolidCircleCursor) -> Self {
        Self {
            center: cursor.center,
            radius: cursor.radius.max(0.0),
            _padding: 0.0,
            color: cursor.color,
        }
    }
}

fn create_solid_circle_cursor_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("solid circle cursor bind group layout"),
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

fn create_solid_circle_cursor_pipeline(
    device: &wgpu::Device,
    bind_group_layout: &wgpu::BindGroupLayout,
) -> wgpu::ComputePipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("solid circle cursor shader"),
        source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("solid circle cursor pipeline layout"),
        bind_group_layouts: &[bind_group_layout],
        push_constant_ranges: &[],
    });

    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("solid circle cursor pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: "render_solid_circle_cursor",
        compilation_options: wgpu::PipelineCompilationOptions::default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_solid_circle_cursor_has_stable_gpu_layout() {
        assert_eq!(std::mem::size_of::<GpuSolidCircleCursor>(), 32);
    }
}
