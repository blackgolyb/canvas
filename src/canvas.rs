use crate::brush::{BrushCommand, StrokeBounds};
use crate::tile::{TileAllocator, TileCoord, TileSlot, TileStore};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StrokeTile {
    pub coord: TileCoord,
    pub slot: TileSlot,
    pub origin_world_pixel: (i32, i32),
}

#[derive(Debug, Default)]
pub struct CanvasCore {
    tiles: TileStore,
    allocator: TileAllocator,
}

impl CanvasCore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tile_count(&self) -> usize {
        self.tiles.len()
    }

    pub fn allocated_slot_count(&self) -> u64 {
        self.allocator.allocated_len()
    }

    pub fn free_slot_count(&self) -> usize {
        self.allocator.free_len()
    }

    pub fn tile_slot(&self, coord: TileCoord) -> Option<TileSlot> {
        self.tiles.get(coord)
    }

    pub fn tiles_intersecting_rect(
        &self,
        origin_x: i32,
        origin_y: i32,
        width: u32,
        height: u32,
    ) -> Vec<StrokeTile> {
        if width == 0 || height == 0 {
            return Vec::new();
        }

        let min = TileCoord::from_world_pixel(origin_x, origin_y);
        let max =
            TileCoord::from_world_pixel(origin_x + width as i32 - 1, origin_y + height as i32 - 1);

        let mut tiles = Vec::new();
        for y in min.y..=max.y {
            for x in min.x..=max.x {
                let coord = TileCoord { x, y };
                if let Some(slot) = self.tiles.get(coord) {
                    tiles.push(StrokeTile {
                        coord,
                        slot,
                        origin_world_pixel: coord.origin_world_pixel(),
                    });
                }
            }
        }

        tiles
    }

    pub fn reserve_tiles_for_bounds(&mut self, bounds: StrokeBounds) -> Vec<StrokeTile> {
        bounds
            .affected_tiles()
            .into_iter()
            .map(|coord| {
                let slot = self
                    .tiles
                    .get_or_insert_with(coord, || self.allocator.allocate());
                StrokeTile {
                    coord,
                    slot,
                    origin_world_pixel: coord.origin_world_pixel(),
                }
            })
            .collect()
    }

    pub fn reserve_tiles_for_brush(&mut self, brush: &impl BrushCommand) -> Vec<StrokeTile> {
        self.reserve_tiles_for_bounds(brush.bounds())
    }

    pub fn release_tile(&mut self, coord: TileCoord) -> Option<TileSlot> {
        let slot = self.tiles.remove(coord)?;
        self.allocator.free(slot);
        Some(slot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brush::{Point, StrokeBounds, StrokePath};
    use crate::brushes::CircleBrushStroke;

    fn stroke() -> CircleBrushStroke {
        CircleBrushStroke {
            path: StrokePath {
                start: Point { x: 0.0, y: 0.0 },
                end: Point { x: 243.0, y: 34.0 },
            },
            start_radius: 10.0,
            end_radius: 34.0,
            color: [1.0, 0.0, 0.0, 1.0],
        }
    }

    #[test]
    fn reserves_slots_for_affected_stroke_tiles() {
        let mut canvas = CanvasCore::new();
        let reserved = canvas.reserve_tiles_for_brush(&stroke());

        assert_eq!(reserved.len(), 8);
        assert_eq!(canvas.tile_count(), 8);
        assert_eq!(canvas.allocated_slot_count(), 8);
        assert_eq!(
            canvas.tile_slot(TileCoord { x: -1, y: -1 }),
            Some(TileSlot {
                page_index: 0,
                layer_index: 0,
            })
        );
        assert_eq!(
            canvas.tile_slot(TileCoord { x: 2, y: 0 }),
            Some(TileSlot {
                page_index: 0,
                layer_index: 7,
            })
        );
        assert_eq!(reserved[0].origin_world_pixel, (-128, -128));
    }

    #[test]
    fn does_not_allocate_duplicate_slots_for_existing_tiles() {
        let mut canvas = CanvasCore::new();

        let first = canvas.reserve_tiles_for_brush(&stroke());
        let second = canvas.reserve_tiles_for_brush(&stroke());

        assert_eq!(first, second);
        assert_eq!(canvas.tile_count(), 8);
        assert_eq!(canvas.allocated_slot_count(), 8);
    }

    #[test]
    fn releases_tiles_for_slot_reuse() {
        let mut canvas = CanvasCore::new();
        let first = canvas.reserve_tiles_for_brush(&stroke());
        let first_slot = first[0].slot;
        let first_coord = first[0].coord;

        assert_eq!(canvas.release_tile(first_coord), Some(first_slot));
        assert_eq!(canvas.tile_count(), 7);
        assert_eq!(canvas.allocated_slot_count(), 8);
        assert_eq!(canvas.free_slot_count(), 1);
    }

    #[test]
    fn returns_only_tiles_intersecting_viewport_rect() {
        let mut canvas = CanvasCore::new();
        canvas.reserve_tiles_for_bounds(StrokeBounds {
            min_x: -8.0,
            min_y: -8.0,
            max_x: 264.0,
            max_y: 136.0,
        });

        let tiles = canvas.tiles_intersecting_rect(120, 0, 32, 128);

        assert_eq!(tiles.len(), 2);
        assert_eq!(tiles[0].coord, TileCoord { x: 0, y: 0 });
        assert_eq!(tiles[1].coord, TileCoord { x: 1, y: 0 });
    }
}
