use std::collections::HashMap;

pub const TILE_SIZE: i32 = 128;
pub const TILE_LAYERS_PER_PAGE: u32 = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TileCoord {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalCoord {
    pub x: u32,
    pub y: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileSlot {
    pub page_index: u32,
    pub layer_index: u32,
}

#[derive(Debug, Default)]
pub struct TileStore {
    tiles: HashMap<TileCoord, TileSlot>,
}

#[derive(Debug, Default)]
pub struct TileAllocator {
    next_slot: u64,
    free_slots: Vec<TileSlot>,
}

impl TileCoord {
    pub fn from_world_pixel(x: i32, y: i32) -> Self {
        Self {
            x: x.div_euclid(TILE_SIZE),
            y: y.div_euclid(TILE_SIZE),
        }
    }

    pub fn origin_world_pixel(self) -> (i32, i32) {
        (self.x * TILE_SIZE, self.y * TILE_SIZE)
    }
}

impl LocalCoord {
    pub fn from_world_pixel(x: i32, y: i32) -> Self {
        Self {
            x: x.rem_euclid(TILE_SIZE) as u32,
            y: y.rem_euclid(TILE_SIZE) as u32,
        }
    }
}

impl TileStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.tiles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tiles.is_empty()
    }

    pub fn get(&self, coord: TileCoord) -> Option<TileSlot> {
        self.tiles.get(&coord).copied()
    }

    pub fn insert(&mut self, coord: TileCoord, slot: TileSlot) -> Option<TileSlot> {
        self.tiles.insert(coord, slot)
    }

    pub fn remove(&mut self, coord: TileCoord) -> Option<TileSlot> {
        self.tiles.remove(&coord)
    }

    pub fn get_or_insert_with(
        &mut self,
        coord: TileCoord,
        slot: impl FnOnce() -> TileSlot,
    ) -> TileSlot {
        *self.tiles.entry(coord).or_insert_with(slot)
    }
}

impl TileAllocator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn allocated_len(&self) -> u64 {
        self.next_slot
    }

    pub fn free_len(&self) -> usize {
        self.free_slots.len()
    }

    pub fn allocate(&mut self) -> TileSlot {
        if let Some(slot) = self.free_slots.pop() {
            return slot;
        }

        let slot = self.next_slot;
        self.next_slot += 1;

        TileSlot {
            page_index: (slot / TILE_LAYERS_PER_PAGE as u64) as u32,
            layer_index: (slot % TILE_LAYERS_PER_PAGE as u64) as u32,
        }
    }

    pub fn free(&mut self, slot: TileSlot) {
        self.free_slots.push(slot);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_positive_world_pixels_to_tile_coords() {
        assert_eq!(TileCoord::from_world_pixel(0, 0), TileCoord { x: 0, y: 0 });
        assert_eq!(
            TileCoord::from_world_pixel(127, 127),
            TileCoord { x: 0, y: 0 }
        );
        assert_eq!(
            TileCoord::from_world_pixel(128, 128),
            TileCoord { x: 1, y: 1 }
        );
        assert_eq!(
            TileCoord::from_world_pixel(255, 255),
            TileCoord { x: 1, y: 1 }
        );
    }

    #[test]
    fn maps_negative_world_pixels_to_tile_coords() {
        assert_eq!(
            TileCoord::from_world_pixel(-1, -1),
            TileCoord { x: -1, y: -1 }
        );
        assert_eq!(
            TileCoord::from_world_pixel(-128, -128),
            TileCoord { x: -1, y: -1 }
        );
        assert_eq!(
            TileCoord::from_world_pixel(-129, -129),
            TileCoord { x: -2, y: -2 }
        );
    }

    #[test]
    fn maps_world_pixels_to_local_coords() {
        assert_eq!(
            LocalCoord::from_world_pixel(0, 0),
            LocalCoord { x: 0, y: 0 }
        );
        assert_eq!(
            LocalCoord::from_world_pixel(127, 127),
            LocalCoord { x: 127, y: 127 }
        );
        assert_eq!(
            LocalCoord::from_world_pixel(128, 128),
            LocalCoord { x: 0, y: 0 }
        );
        assert_eq!(
            LocalCoord::from_world_pixel(-1, -1),
            LocalCoord { x: 127, y: 127 }
        );
        assert_eq!(
            LocalCoord::from_world_pixel(-128, -128),
            LocalCoord { x: 0, y: 0 }
        );
        assert_eq!(
            LocalCoord::from_world_pixel(-129, -129),
            LocalCoord { x: 127, y: 127 }
        );
    }

    #[test]
    fn returns_tile_origin_world_pixel() {
        assert_eq!(TileCoord { x: 0, y: 0 }.origin_world_pixel(), (0, 0));
        assert_eq!(TileCoord { x: 1, y: 2 }.origin_world_pixel(), (128, 256));
        assert_eq!(
            TileCoord { x: -1, y: -2 }.origin_world_pixel(),
            (-128, -256)
        );
    }

    #[test]
    fn stores_sparse_tile_slots() {
        let mut store = TileStore::new();
        let coord = TileCoord { x: -3, y: 4 };
        let slot = TileSlot {
            page_index: 1,
            layer_index: 42,
        };

        assert!(store.is_empty());
        assert_eq!(store.get(coord), None);

        store.insert(coord, slot);

        assert_eq!(store.len(), 1);
        assert_eq!(store.get(coord), Some(slot));
    }

    #[test]
    fn removes_sparse_tile_slots() {
        let mut store = TileStore::new();
        let coord = TileCoord { x: -3, y: 4 };
        let slot = TileSlot {
            page_index: 1,
            layer_index: 42,
        };

        store.insert(coord, slot);

        assert_eq!(store.remove(coord), Some(slot));
        assert_eq!(store.get(coord), None);
        assert!(store.is_empty());
    }

    #[test]
    fn get_or_insert_keeps_existing_slot() {
        let mut store = TileStore::new();
        let coord = TileCoord { x: 2, y: 3 };
        let first = TileSlot {
            page_index: 0,
            layer_index: 7,
        };
        let second = TileSlot {
            page_index: 9,
            layer_index: 9,
        };

        assert_eq!(store.get_or_insert_with(coord, || first), first);
        assert_eq!(store.get_or_insert_with(coord, || second), first);
        assert_eq!(store.len(), 1);
    }

    #[test]
    fn allocates_slots_across_pages() {
        let mut allocator = TileAllocator::new();

        assert_eq!(
            allocator.allocate(),
            TileSlot {
                page_index: 0,
                layer_index: 0,
            }
        );

        for _ in 1..TILE_LAYERS_PER_PAGE {
            allocator.allocate();
        }

        assert_eq!(
            allocator.allocate(),
            TileSlot {
                page_index: 1,
                layer_index: 0,
            }
        );
        assert_eq!(allocator.allocated_len(), TILE_LAYERS_PER_PAGE as u64 + 1);
    }

    #[test]
    fn reuses_freed_slots_before_allocating_new_slots() {
        let mut allocator = TileAllocator::new();
        let first = allocator.allocate();
        let second = allocator.allocate();

        allocator.free(first);

        assert_eq!(allocator.free_len(), 1);
        assert_eq!(allocator.allocate(), first);
        assert_eq!(allocator.allocated_len(), 2);
        assert_eq!(allocator.allocate().layer_index, 2);
        assert_eq!(allocator.allocated_len(), 3);

        let _ = second;
    }
}
