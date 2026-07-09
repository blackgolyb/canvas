use crate::background::DottedBackground;

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

use super::super::tile_store::TILE_FORMAT;
use super::super::viewport::{Viewport, ViewportRenderTarget};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct GpuDottedBackground {
    pub origin_x: i32,
    pub origin_y: i32,
    pub spacing: f32,
    pub radius: f32,
    pub background_color: [f32; 4],
    pub dot_color: [f32; 4],
}

pub struct DottedBackgroundGpu {
    bind_group_layout: wgpu::BindGroupLayout,
    pipeline: wgpu::ComputePipeline,
}

impl DottedBackgroundGpu {
    pub fn new(device: &wgpu::Device) -> Self {
        let bind_group_layout = create_dotted_background_bind_group_layout(device);
        let pipeline = create_dotted_background_pipeline(device, &bind_group_layout);

        Self {
            bind_group_layout,
            pipeline,
        }
    }

    pub fn render(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        viewport: Viewport,
        background: DottedBackground,
        target: &ViewportRenderTarget,
    ) {
        let gpu_background = GpuDottedBackground::new(viewport, background);
        let background_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("dotted background uniform buffer"),
            contents: bytemuck::bytes_of(&gpu_background),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("dotted background bind group"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: background_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(target.view()),
                },
            ],
        });

        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("dotted background compute pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(target.width().div_ceil(8), target.height().div_ceil(8), 1);
    }
}

impl GpuDottedBackground {
    pub fn new(viewport: Viewport, background: DottedBackground) -> Self {
        Self {
            origin_x: viewport.origin_x,
            origin_y: viewport.origin_y,
            spacing: background.spacing.max(1.0),
            radius: background.radius.max(0.0),
            background_color: background.background_color,
            dot_color: background.dot_color,
        }
    }
}

fn create_dotted_background_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("dotted background bind group layout"),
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
                    access: wgpu::StorageTextureAccess::WriteOnly,
                    format: TILE_FORMAT,
                    view_dimension: wgpu::TextureViewDimension::D2,
                },
                count: None,
            },
        ],
    })
}

fn create_dotted_background_pipeline(
    device: &wgpu::Device,
    bind_group_layout: &wgpu::BindGroupLayout,
) -> wgpu::ComputePipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("dotted background shader"),
        source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("dotted background pipeline layout"),
        bind_group_layouts: &[bind_group_layout],
        push_constant_ranges: &[],
    });

    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("dotted background pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: "render_dotted_background",
        compilation_options: wgpu::PipelineCompilationOptions::default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_dotted_background_has_stable_gpu_layout() {
        assert_eq!(std::mem::size_of::<GpuDottedBackground>(), 48);
    }
}
