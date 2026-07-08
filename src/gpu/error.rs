use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub enum GpuError {
    AdapterNotFound,
    BufferMap(wgpu::BufferAsyncError),
    BufferMapChannelClosed,
    MissingFeature(&'static str),
    MissingLimit(&'static str),
    MissingTextureFeature(&'static str),
    RequestDevice(wgpu::RequestDeviceError),
}

impl fmt::Display for GpuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AdapterNotFound => f.write_str("no compatible GPU adapter found"),
            Self::BufferMap(error) => write!(f, "failed to map GPU readback buffer: {error}"),
            Self::BufferMapChannelClosed => f.write_str("GPU readback callback channel closed"),
            Self::MissingFeature(feature) => {
                write!(f, "GPU adapter is missing required feature: {feature}")
            }
            Self::MissingLimit(limit) => {
                write!(f, "GPU adapter is missing required limit: {limit}")
            }
            Self::MissingTextureFeature(feature) => {
                write!(
                    f,
                    "tile texture format is missing required feature: {feature}"
                )
            }
            Self::RequestDevice(error) => write!(f, "failed to create GPU device: {error}"),
        }
    }
}

impl Error for GpuError {}
