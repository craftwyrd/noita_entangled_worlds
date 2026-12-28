use std::sync::atomic::Ordering;

use image::RgbaImage;
use rustc_hash::FxHashMap;

use eframe::egui::load::TexturePoll;
use eframe::egui::{
    Color32, ColorImage, Context, Key, Rect, Sense, SizeHint, TextureOptions, Ui, Vec2,
    include_image, pos2,
};
use eframe::epaint::TextureHandle;

use shared::WorldPos;

use crate::NetManStopOnDrop;
use crate::net::chunk_map::create_image;
use crate::net::omni::OmniPeerId;
use crate::net::world::world_model::{CHUNK_SIZE, ChunkCoord};

/// Drawing a chunk takes a bit, the rest is left for the next frames.
const MAX_DRAWN_PER_FRAME: usize = 64;

struct ChunkTexture {
    texture: TextureHandle,
    /// See `create_image`.
    step: usize,
}

/// How many pixels of a chunk can be skipped when it takes `size` pixels on the screen.
fn step_for_size(size: f32) -> usize {
    let mut step = 1;
    while step < CHUNK_SIZE / 2 && (CHUNK_SIZE / (step * 2)) as f32 >= size {
        step *= 2;
    }
    step
}

pub struct ImageMap {
    textures: FxHashMap<ChunkCoord, ChunkTexture>,
    zoom: f32,
    offset: Vec2,
    players: FxHashMap<OmniPeerId, (Option<WorldPos>, bool, bool, TextureHandle)>,
    notplayer: Option<TexturePoll>,
    centered_on: Option<OmniPeerId>,
    dont_scale: bool,
}
impl Default for ImageMap {
    fn default() -> Self {
        Self {
            textures: FxHashMap::default(),
            zoom: 1.0,
            offset: Vec2::new(f32::MAX, f32::MAX),
            players: Default::default(),
            notplayer: None,
            centered_on: None,
            dont_scale: false,
        }
    }
}
impl ImageMap {
    /// Keeps textures only for the chunks inside of `rect`, so that memory use depends on the size of
    /// the window and not on how much of the world is explored.
    fn update_textures(&mut self, netman: &NetManStopOnDrop, ctx: &Context, rect: Rect) {
        let tile_size = self.zoom * CHUNK_SIZE as f32;
        let min = (rect.min - self.offset) / tile_size;
        let max = (rect.max - self.offset) / tile_size;
        let is_visible = |coord: ChunkCoord| {
            let (x, y) = (coord.0 as f32, coord.1 as f32);
            x + 1.0 >= min.x && x <= max.x && y + 1.0 >= min.y && y <= max.y
        };
        self.textures.retain(|coord, _| is_visible(*coord));

        let colors = netman.colors.lock().unwrap().clone();
        if colors.is_empty() {
            return;
        }
        let step = step_for_size(tile_size * ctx.pixels_per_point());
        let chunks = netman.chunk_map.lock().unwrap().take_to_draw(
            MAX_DRAWN_PER_FRAME,
            is_visible,
            |coord| self.textures.get(&coord).is_some_and(|t| t.step == step),
        );
        if chunks.len() == MAX_DRAWN_PER_FRAME {
            ctx.request_repaint();
        }
        for (coord, chunk) in chunks {
            let img = create_image(&chunk, &colors, step);
            let size = [img.width() as usize, img.height() as usize];
            let texture = ctx.load_texture(
                format!("{}x{}", coord.0, coord.1),
                ColorImage::from_rgba_unmultiplied(size, img.as_flat_samples().as_slice()),
                TextureOptions::NEAREST,
            );
            self.textures.insert(coord, ChunkTexture { texture, step });
        }
    }

    pub fn update_player_textures(
        &mut self,
        ui: &mut Ui,
        map: &FxHashMap<OmniPeerId, (Option<WorldPos>, bool, bool, RgbaImage)>,
    ) {
        for (p, (coord, is_dead, does_exist, img)) in map {
            if !self.players.contains_key(p) {
                let name = format!("{p}");
                let size = [img.width() as usize, img.height() as usize];
                let color_image =
                    ColorImage::from_rgba_unmultiplied(size, img.as_flat_samples().as_slice());
                let tex = ui
                    .ctx()
                    .load_texture(name, color_image, TextureOptions::NEAREST);
                self.players
                    .insert(*p, (*coord, *is_dead, *does_exist, tex));
            }
            self.players.entry(*p).and_modify(|(w, b, d, _)| {
                *w = *coord;
                *b = *is_dead;
                *d = *does_exist;
            });
        }
    }

    pub fn ui(&mut self, ui: &mut Ui, netman: &NetManStopOnDrop, ctx: &Context) {
        if self.offset == Vec2::new(f32::MAX, f32::MAX) {
            self.offset = Vec2::new(ui.available_width() / 2.0, ui.available_height() / 2.0);
        }
        if netman.reset_map.load(Ordering::Relaxed) {
            netman.reset_map.store(false, Ordering::Relaxed);
            self.textures.clear();
        }
        if self.notplayer.is_none() {
            self.notplayer = include_image!("../assets/notplayer.png")
                .load(ctx, TextureOptions::NEAREST, SizeHint::Size(7, 17))
                .ok();
        }
        {
            self.update_player_textures(ui, &netman.players_sprite.lock().unwrap());
        }
        let response = ui.interact(
            ui.available_rect_before_wrap(),
            ui.id().with("map_interact"),
            Sense::drag(),
        );
        if response.dragged() {
            self.offset += response.drag_delta();
        }

        if ui.input(|i| i.raw_scroll_delta.y) != 0.0 {
            let mouse_pos = ui.input(|i| i.pointer.latest_pos().unwrap_or_default());
            let mouse_relative = mouse_pos - self.offset;
            let zoom_factor = 2.0_f32.powf(ui.input(|i| i.raw_scroll_delta.y / 256.0));
            self.zoom *= zoom_factor;
            let new_mouse_relative = mouse_relative * zoom_factor;
            self.offset = mouse_pos - new_mouse_relative;
        }
        let s = 32.0;
        if ui.input(|i| i.keys_down.contains(&Key::W) || i.keys_down.contains(&Key::ArrowUp)) {
            self.offset.y += s
        }
        if ui.input(|i| i.keys_down.contains(&Key::S) || i.keys_down.contains(&Key::ArrowDown)) {
            self.offset.y -= s
        }
        if ui.input(|i| i.keys_down.contains(&Key::A) || i.keys_down.contains(&Key::ArrowLeft)) {
            self.offset.x += s
        }
        if ui.input(|i| i.keys_down.contains(&Key::D) || i.keys_down.contains(&Key::ArrowRight)) {
            self.offset.x -= s
        }
        if ui.input(|i| i.key_released(Key::Q)) {
            self.zoom *= 2.0 / 3.0
        }
        if ui.input(|i| i.key_released(Key::E)) {
            self.zoom *= 3.0 / 2.0
        }
        if ui.input(|i| i.key_released(Key::X)) {
            self.dont_scale = !self.dont_scale
        }
        let q = ui.input(|i| i.key_released(Key::Z));
        let e = ui.input(|i| i.key_released(Key::C));
        if q || e {
            let players: Vec<OmniPeerId> = self
                .players
                .iter()
                .filter_map(|(a, (c, _, d, _))| if c.is_some() && !d { Some(a) } else { None })
                .cloned()
                .collect();
            self.centered_on = if !players.is_empty() {
                if let Some(id) = self.centered_on {
                    if let Some(i) = players.iter().position(|o| *o == id) {
                        let i = if q { i as i32 - 1 } else { i as i32 + 1 }
                            .rem_euclid(players.len() as i32 + 1)
                            as usize;
                        if i == players.len() {
                            None
                        } else {
                            Some(players[i])
                        }
                    } else {
                        Some(players[0])
                    }
                } else if q {
                    Some(players[players.len() - 1])
                } else {
                    Some(players[0])
                }
            } else {
                None
            }
        }
        let tile_size = self.zoom * 128.0;
        if let Some(peer) = self.centered_on
            && let Some((Some(pos), _, _, _)) = self.players.get(&peer)
        {
            self.offset = Vec2::new(ui.available_width() / 2.0, ui.available_height() / 2.0)
                - Vec2::new(
                    pos.x as f32 * tile_size / 128.0,
                    (pos.y - 12) as f32 * tile_size / 128.0,
                )
        }
        self.update_textures(netman, ctx, ui.clip_rect());
        let painter = ui.painter();
        for (coord, ChunkTexture { texture, .. }) in &self.textures {
            let pos =
                self.offset + Vec2::new(coord.0 as f32 * tile_size, coord.1 as f32 * tile_size);
            let rect = Rect::from_min_size(pos.to_pos2(), Vec2::splat(tile_size));
            painter.image(
                texture.id(),
                rect,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        for (pos, is_dead, does_exist, tex) in self.players.values() {
            if *does_exist {
                continue;
            }
            if let Some(pos) = pos {
                let pos = self.offset
                    + Vec2::new(
                        pos.x as f32 * tile_size / 128.0,
                        (pos.y - 12) as f32 * tile_size / 128.0,
                    );
                let mut tile_size = tile_size;
                if self.dont_scale && self.zoom < 1.0 {
                    tile_size = 128.0
                }
                let rect = Rect::from_min_size(
                    pos.to_pos2(),
                    Vec2::new(7.0 * tile_size / 128.0, 16.0 * tile_size / 128.0),
                );
                if *is_dead {
                    if let Some(tex) = &self.notplayer
                        && let Some(id) = tex.texture_id()
                    {
                        painter.image(
                            id,
                            rect,
                            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                } else {
                    painter.image(
                        tex.id(),
                        rect,
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::step_for_size;

    #[test]
    fn step_keeps_at_least_one_pixel_per_screen_pixel() {
        assert_eq!(step_for_size(500.0), 1);
        assert_eq!(step_for_size(128.0), 1);
        assert_eq!(step_for_size(65.0), 1);
        assert_eq!(step_for_size(64.0), 2);
        assert_eq!(step_for_size(10.0), 8);
        assert_eq!(step_for_size(0.01), 64);
    }
}
