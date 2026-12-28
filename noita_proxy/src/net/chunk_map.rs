use image::{Rgba, RgbaImage};
use rustc_hash::{FxHashMap, FxHashSet};

use super::world::world_model::{
    CHUNK_SIZE, ChunkCoord, ChunkData,
    chunk::{Chunk, PixelFlags},
};

/// Chunks that can be shown on the chunk map. They are kept in their compact form, images are only
/// made for the ones that are looked at.
#[derive(Default)]
pub(crate) struct ChunkMap {
    chunks: FxHashMap<ChunkCoord, ChunkData>,
    /// Chunks that have changed since they were last taken for drawing.
    changed: FxHashSet<ChunkCoord>,
}

impl ChunkMap {
    pub(crate) fn extend(&mut self, chunks: impl IntoIterator<Item = (ChunkCoord, ChunkData)>) {
        for (coord, chunk) in chunks {
            self.changed.insert(coord);
            self.chunks.insert(coord, chunk);
        }
    }

    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }

    /// Returns up to `limit` visible chunks that aren't drawn yet or have changed since.
    pub(crate) fn take_to_draw(
        &mut self,
        limit: usize,
        is_visible: impl Fn(ChunkCoord) -> bool,
        is_drawn: impl Fn(ChunkCoord) -> bool,
    ) -> Vec<(ChunkCoord, ChunkData)> {
        let to_draw: Vec<_> = self
            .chunks
            .iter()
            .filter(|(coord, _)| {
                is_visible(**coord) && (self.changed.contains(coord) || !is_drawn(**coord))
            })
            .take(limit)
            .map(|(coord, chunk)| (*coord, chunk.clone()))
            .collect();
        for (coord, _) in &to_draw {
            self.changed.remove(coord);
        }
        to_draw
    }
}

/// Only every `step`th pixel is drawn, `step` has to be a power of two.
pub(crate) fn create_image(
    chunk: &ChunkData,
    materials: &FxHashMap<u16, u32>,
    step: usize,
) -> RgbaImage {
    let mut working_chunk = Chunk::default();
    chunk.apply_to_chunk(&mut working_chunk);
    let size = (CHUNK_SIZE / step) as u32;
    RgbaImage::from_fn(size, size, |x, y| {
        let pixel = working_chunk.pixel(y as usize * step * CHUNK_SIZE + x as usize * step);
        match materials.get(&pixel.material) {
            Some(color) if pixel.flags != PixelFlags::Unknown => {
                let [a, r, g, b] = color.to_be_bytes();
                Rgba([r, g, b, a])
            }
            _ => Rgba([0; 4]),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(n: i32) -> ChunkMap {
        let mut map = ChunkMap::default();
        map.extend((0..n).map(|x| (ChunkCoord(x, 0), ChunkData::make_random())));
        map
    }

    #[test]
    fn only_visible_chunks_are_drawn() {
        let mut map = map(10);
        let mut drawn: Vec<_> = map
            .take_to_draw(100, |c| c.0 < 3, |_| false)
            .iter()
            .map(|(c, _)| c.0)
            .collect();
        drawn.sort();
        assert_eq!(drawn, [0, 1, 2]);
    }

    #[test]
    fn chunks_are_drawn_again_only_after_a_change() {
        let mut map = map(5);
        assert_eq!(map.take_to_draw(3, |_| true, |_| false).len(), 3);
        // The rest is still marked as changed.
        assert_eq!(map.take_to_draw(100, |_| true, |_| true).len(), 2);
        assert!(map.take_to_draw(100, |_| true, |_| true).is_empty());
        map.extend([(ChunkCoord(1, 0), ChunkData::make_random())]);
        let again = map.take_to_draw(100, |_| true, |_| true);
        assert_eq!(again.len(), 1);
        assert_eq!(again[0].0, ChunkCoord(1, 0));
    }

    #[test]
    fn smaller_image_keeps_colors() {
        // Material of pixel i is i % 512.
        let chunk = ChunkData::make_random();
        let materials = (0..512).map(|m| (m, 0xFF00_0000 | m as u32)).collect();
        let full = create_image(&chunk, &materials, 1);
        let small = create_image(&chunk, &materials, 4);
        assert_eq!(full.dimensions(), (128, 128));
        assert_eq!(small.dimensions(), (32, 32));
        assert_eq!(full.get_pixel(5, 1).0, [0, 0, 128 + 5, 255]);
        for (x, y, px) in small.enumerate_pixels() {
            assert_eq!(px, full.get_pixel(x * 4, y * 4));
        }
    }
}
