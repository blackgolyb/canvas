pub mod dotted;
pub mod lines;
pub mod solid;

pub use dotted::DottedBackground;
pub use lines::LineBackground;
pub use solid::SolidBackground;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CanvasBackground {
    Transparent,
    Solid(SolidBackground),
    Dotted(DottedBackground),
    Lines(LineBackground),
}

impl Default for CanvasBackground {
    fn default() -> Self {
        Self::Transparent
    }
}
