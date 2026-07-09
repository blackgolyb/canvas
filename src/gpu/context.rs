use crate::tile::TILE_LAYERS_PER_PAGE;

use super::error::GpuError;
use super::tile_store::TILE_FORMAT;

pub async fn request_device() -> Result<(wgpu::Device, wgpu::Queue), GpuError> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN,
        ..Default::default()
    });
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        })
        .await
        .ok_or(GpuError::AdapterNotFound)?;

    let required_features = wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES;
    if !adapter.features().contains(required_features) {
        return Err(GpuError::MissingFeature(
            "TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES",
        ));
    }

    let format_features = adapter.get_texture_format_features(TILE_FORMAT);
    if !format_features
        .flags
        .contains(wgpu::TextureFormatFeatureFlags::STORAGE_READ_WRITE)
    {
        return Err(GpuError::MissingTextureFeature(
            "Rgba8Unorm STORAGE_READ_WRITE",
        ));
    }

    let adapter_limits = adapter.limits();
    if adapter_limits.max_texture_array_layers < TILE_LAYERS_PER_PAGE {
        return Err(GpuError::MissingLimit(
            "max_texture_array_layers >= TILE_LAYERS_PER_PAGE",
        ));
    }

    let required_limits = wgpu::Limits {
        max_texture_array_layers: TILE_LAYERS_PER_PAGE,
        ..wgpu::Limits::default()
    };

    adapter
        .request_device(
            &wgpu::DeviceDescriptor {
                label: Some("canvas core device"),
                required_features,
                required_limits,
            },
            None,
        )
        .await
        .map_err(GpuError::RequestDevice)
}
