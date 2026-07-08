use crate::brush::{BrushCommand, StrokeBounds, StrokePath};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EraseBrushStroke {
    pub path: StrokePath,
    pub start_radius: f32,
    pub end_radius: f32,
    pub strength: f32,
}

impl BrushCommand for EraseBrushStroke {
    fn bounds(&self) -> StrokeBounds {
        StrokeBounds {
            min_x: (self.path.start.x - self.start_radius).min(self.path.end.x - self.end_radius),
            min_y: (self.path.start.y - self.start_radius).min(self.path.end.y - self.end_radius),
            max_x: (self.path.start.x + self.start_radius).max(self.path.end.x + self.end_radius),
            max_y: (self.path.start.y + self.start_radius).max(self.path.end.y + self.end_radius),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brush::Point;
    use crate::tile::TileCoord;

    #[test]
    fn finds_affected_tiles_for_erase_stroke() {
        let stroke = EraseBrushStroke {
            path: StrokePath {
                start: Point { x: 64.0, y: 64.0 },
                end: Point { x: 64.0, y: 64.0 },
            },
            start_radius: 20.0,
            end_radius: 20.0,
            strength: 1.0,
        };

        assert_eq!(stroke.affected_tiles(), vec![TileCoord { x: 0, y: 0 }]);
    }
}
