use crate::brush::{BrushCommand, StrokeBounds, StrokePath};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CircleBrushStroke {
    pub path: StrokePath,
    pub start_radius: f32,
    pub end_radius: f32,
    pub color: [f32; 4],
}

impl BrushCommand for CircleBrushStroke {
    fn bounds(&self) -> StrokeBounds {
        StrokeBounds {
            min_x: (self.path.start.x - self.start_radius).min(self.path.end.x - self.end_radius),
            min_y: (self.path.start.y - self.start_radius).min(self.path.end.y - self.end_radius),
            max_x: (self.path.start.x + self.start_radius).max(self.path.end.x + self.end_radius),
            max_y: (self.path.start.y + self.start_radius).max(self.path.end.y + self.end_radius),
        }
    }
}

impl CircleBrushStroke {
    pub fn premultiplied_color(&self) -> [f32; 4] {
        let alpha = self.color[3];
        [
            self.color[0] * alpha,
            self.color[1] * alpha,
            self.color[2] * alpha,
            alpha,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brush::Point;
    use crate::tile::TileCoord;

    fn stroke(start: Point, end: Point, start_radius: f32, end_radius: f32) -> CircleBrushStroke {
        CircleBrushStroke {
            path: StrokePath { start, end },
            start_radius,
            end_radius,
            color: [1.0, 0.0, 0.0, 1.0],
        }
    }

    #[test]
    fn computes_stroke_bounds() {
        let stroke = stroke(
            Point { x: 0.0, y: 0.0 },
            Point { x: 243.0, y: 34.0 },
            10.0,
            34.0,
        );

        assert_eq!(
            stroke.bounds(),
            StrokeBounds {
                min_x: -10.0,
                min_y: -10.0,
                max_x: 277.0,
                max_y: 68.0,
            }
        );
    }

    #[test]
    fn finds_affected_tiles_for_example_stroke() {
        let stroke = stroke(
            Point { x: 0.0, y: 0.0 },
            Point { x: 243.0, y: 34.0 },
            10.0,
            34.0,
        );

        assert_eq!(
            stroke.affected_tiles(),
            vec![
                TileCoord { x: -1, y: -1 },
                TileCoord { x: 0, y: -1 },
                TileCoord { x: 1, y: -1 },
                TileCoord { x: 2, y: -1 },
                TileCoord { x: -1, y: 0 },
                TileCoord { x: 0, y: 0 },
                TileCoord { x: 1, y: 0 },
                TileCoord { x: 2, y: 0 },
            ]
        );
    }

    #[test]
    fn finds_single_tile_for_small_stroke_inside_tile() {
        let stroke = stroke(
            Point { x: 10.0, y: 10.0 },
            Point { x: 20.0, y: 20.0 },
            4.0,
            4.0,
        );

        assert_eq!(stroke.affected_tiles(), vec![TileCoord { x: 0, y: 0 }]);
    }

    #[test]
    fn finds_affected_tiles_across_negative_coords() {
        let stroke = stroke(
            Point {
                x: -140.0,
                y: -10.0,
            },
            Point { x: -1.0, y: -1.0 },
            5.0,
            5.0,
        );

        assert_eq!(
            stroke.affected_tiles(),
            vec![
                TileCoord { x: -2, y: -1 },
                TileCoord { x: -1, y: -1 },
                TileCoord { x: 0, y: -1 },
                TileCoord { x: -2, y: 0 },
                TileCoord { x: -1, y: 0 },
                TileCoord { x: 0, y: 0 },
            ]
        );
    }

    #[test]
    fn converts_straight_color_to_premultiplied_color() {
        let stroke = CircleBrushStroke {
            path: StrokePath {
                start: Point { x: 0.0, y: 0.0 },
                end: Point { x: 1.0, y: 1.0 },
            },
            start_radius: 1.0,
            end_radius: 1.0,
            color: [0.5, 0.25, 1.0, 0.5],
        };

        assert_eq!(stroke.premultiplied_color(), [0.25, 0.125, 0.5, 0.5]);
    }
}
