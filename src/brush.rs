use crate::tile::TileCoord;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrokePath {
    pub start: Point,
    pub end: Point,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrokeBounds {
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
}

pub trait BrushCommand {
    fn bounds(&self) -> StrokeBounds;

    fn affected_tiles(&self) -> Vec<TileCoord> {
        self.bounds().affected_tiles()
    }
}

impl StrokeBounds {
    pub fn affected_tiles(self) -> Vec<TileCoord> {
        let start =
            TileCoord::from_world_pixel(self.min_x.floor() as i32, self.min_y.floor() as i32);
        let end = TileCoord::from_world_pixel(self.max_x.floor() as i32, self.max_y.floor() as i32);
        let mut tiles =
            Vec::with_capacity(((end.x - start.x + 1) * (end.y - start.y + 1)) as usize);

        for y in start.y..=end.y {
            for x in start.x..=end.x {
                tiles.push(TileCoord { x, y });
            }
        }

        tiles
    }
}
