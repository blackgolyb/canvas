#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolidCircleCursor {
    pub center: [f32; 2],
    pub radius: f32,
    pub color: [f32; 4],
}
