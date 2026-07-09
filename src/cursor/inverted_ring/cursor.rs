#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InvertedRingCursor {
    pub center: [f32; 2],
    pub radius: f32,
    pub border_width: f32,
}
