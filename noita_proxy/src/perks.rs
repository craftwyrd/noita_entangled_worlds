use eframe::egui::{
    Align, Button, Color32, Context, Frame, Id, Image, ImageSource, Label, Layout, Modal, Rect,
    RichText, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, TextureOptions, Ui, UiBuilder, Vec2,
    load::Bytes, pos2, vec2,
};
use fluent_templates::fluent_bundle::FluentValue;

use crate::lang::{tr, tr_a};

struct Perk {
    id: &'static str,
    icon: &'static [u8],
}

impl Perk {
    fn name(&self) -> String {
        tr(&format!("perk_name_{}", self.id))
    }
}

macro_rules! perks {
    ($($id:ident,)*) => {
        /// Every perk of the base game, in the order of the game's `perk_list.lua`.
        const PERKS: &[Perk] = &[$(Perk {
            id: stringify!($id),
            icon: include_bytes!(concat!("../assets/perks/", stringify!($id), ".png")),
        },)*];
    };
}

perks! {
    CRITICAL_HIT,
    BREATH_UNDERWATER,
    EXTRA_MONEY,
    EXTRA_MONEY_TRICK_KILL,
    GOLD_IS_FOREVER,
    TRICK_BLOOD_MONEY,
    EXPLODING_GOLD,
    HOVER_BOOST,
    FASTER_LEVITATION,
    MOVEMENT_FASTER,
    STRONG_KICK,
    TELEKINESIS,
    REPELLING_CAPE,
    EXPLODING_CORPSES,
    SAVING_GRACE,
    INVISIBILITY,
    GLOBAL_GORE,
    REMOVE_FOG_OF_WAR,
    LEVITATION_TRAIL,
    VAMPIRISM,
    EXTRA_HP,
    HEARTS_MORE_EXTRA_HP,
    GLASS_CANNON,
    LOW_HP_DAMAGE_BOOST,
    RESPAWN,
    WORM_ATTRACTOR,
    RADAR_ENEMY,
    FOOD_CLOCK,
    IRON_STOMACH,
    WAND_RADAR,
    ITEM_RADAR,
    MOON_RADAR,
    MAP,
    PROTECTION_FIRE,
    PROTECTION_RADIOACTIVITY,
    PROTECTION_EXPLOSION,
    PROTECTION_MELEE,
    PROTECTION_ELECTRICITY,
    TELEPORTITIS,
    TELEPORTITIS_DODGE,
    STAINLESS_ARMOUR,
    EDIT_WANDS_EVERYWHERE,
    NO_WAND_EDITING,
    WAND_EXPERIMENTER,
    ADVENTURER,
    ABILITY_ACTIONS_MATERIALIZED,
    PROJECTILE_HOMING,
    PROJECTILE_HOMING_SHOOTER,
    UNLIMITED_SPELLS,
    FREEZE_FIELD,
    FIRE_GAS,
    DISSOLVE_POWDERS,
    BLEED_SLIME,
    BLEED_OIL,
    BLEED_GAS,
    SHIELD,
    REVENGE_EXPLOSION,
    REVENGE_TENTACLE,
    REVENGE_RATS,
    REVENGE_BULLET,
    ATTACK_FOOT,
    LEGGY_FEET,
    PLAGUE_RATS,
    VOMIT_RATS,
    CORDYCEPS,
    MOLD,
    WORM_SMALLER_HOLES,
    PROJECTILE_REPULSION,
    RISKY_CRITICAL,
    FUNGAL_DISEASE,
    PROJECTILE_SLOW_FIELD,
    PROJECTILE_REPULSION_SECTOR,
    PROJECTILE_EATER_SECTOR,
    ORBIT,
    ANGRY_GHOST,
    HUNGRY_GHOST,
    DEATH_GHOST,
    HOMUNCULUS,
    LUKKI_MINION,
    ELECTRICITY,
    ATTRACT_ITEMS,
    EXTRA_KNOCKBACK,
    LOWER_SPREAD,
    LOW_RECOIL,
    BOUNCE,
    FAST_PROJECTILES,
    ALWAYS_CAST,
    EXTRA_MANA,
    NO_MORE_SHUFFLE,
    NO_MORE_KNOCKBACK,
    DUPLICATE_PROJECTILE,
    FASTER_WANDS,
    EXTRA_SLOTS,
    CONTACT_DAMAGE,
    EXTRA_PERK,
    PERKS_LOTTERY,
    GAMBLE,
    EXTRA_SHOP_ITEM,
    GENOME_MORE_HATRED,
    GENOME_MORE_LOVE,
    PEACE_WITH_GODS,
    MANA_FROM_KILLS,
    ANGRY_LEVITATION,
    LASER_AIM,
    PERSONAL_LASER,
    MEGA_BEAM_STONE,
}

/// Perks that are known to misbehave in multiplayer, with the translation key of the reason.
const RECOMMENDED_BANS: &[(&str, &str)] = &[
    // https://github.com/IntQuant/noita_entangled_worlds/issues/447
    ("HOMUNCULUS", "perk_ban_reason_homunculus"),
    // https://github.com/IntQuant/noita_entangled_worlds/issues/381
    ("SAVING_GRACE", "perk_ban_reason_saving_grace"),
];

/// Must match `global_perks` in `quant.ew/files/core/perk_fns.lua`.
const GLOBAL_PERKS: &[&str] = &[
    "NO_MORE_SHUFFLE",
    "UNLIMITED_SPELLS",
    "TRICK_BLOOD_MONEY",
    "GOLD_IS_FOREVER",
    "EXTRA_MONEY_TRICK_KILL",
    "EXTRA_MONEY",
    "PEACE_WITH_GODS",
    "EXTRA_SHOP_ITEM",
    "GENOME_MORE_LOVE",
    "GENOME_MORE_HATRED",
    "GLOBAL_GORE",
];

const TILE_HEIGHT: f32 = 32.0;
const MIN_TILE_WIDTH: f32 = 190.0;
const BANNED: TileStyle = TileStyle {
    color: Color32::from_rgb(215, 80, 70),
    mark: "🚫",
};
const SHARED: TileStyle = TileStyle {
    color: Color32::from_rgb(95, 175, 90),
    mark: "✔",
};

/// How a selected tile looks.
struct TileStyle {
    color: Color32,
    mark: &'static str,
}

/// The perk popup that is currently open, kept in egui's temporary memory.
#[derive(Clone, Copy, PartialEq)]
enum Popup {
    Bans,
    SharedGlobals,
}

impl Popup {
    fn memory_id() -> Id {
        Id::new("perk_popup")
    }

    fn search_id() -> Id {
        Id::new("perk_popup_search")
    }

    fn current(ctx: &Context) -> Option<Self> {
        ctx.data(|data| data.get_temp(Self::memory_id()))
    }

    fn open(self, ctx: &Context) {
        ctx.data_mut(|data| {
            data.insert_temp(Self::memory_id(), self);
            data.remove::<String>(Self::search_id());
        });
    }

    fn close(ctx: &Context) {
        ctx.data_mut(|data| data.remove::<Self>(Self::memory_id()));
    }
}

/// Lists are comma separated ids. The Lua side does not trim them, so neither does this.
fn list_contains(list: &str, id: &str) -> bool {
    list.split(',').any(|item| item == id)
}

fn list_set(list: &mut String, id: &str, present: bool) {
    let mut items: Vec<&str> = list
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty() && *item != id)
        .collect();
    if present {
        items.push(id);
    }
    *list = items.join(",");
}

fn is_banned(list: &str, perk: &Perk) -> bool {
    list_contains(list, perk.id)
}

fn count_text(key: &str, count: usize) -> String {
    tr_a(key, &[("count".to_owned(), FluentValue::from(count))])
}

fn ban_count_text(ban_list: &str) -> String {
    let count = ban_list.split(',').filter(|id| !id.is_empty()).count();
    count_text("perk_ban_count", count)
}

fn shared_count_text(disabled_globals: &str) -> String {
    let count = GLOBAL_PERKS
        .iter()
        .filter(|id| !list_contains(disabled_globals, id))
        .count();
    count_text("shared_globals_count", count)
}

/// Shows a button and a summary for each perk list, and the popup that edits it.
/// With `enabled` unset the popups can still be opened, but only to look at the lists.
/// Returns whether the ban list and the list of globals that are not shared were changed.
pub fn show_settings(
    ui: &mut Ui,
    enabled: bool,
    ban_list: &mut String,
    disabled_globals: &mut String,
) -> (bool, bool) {
    for (popup, title, summary) in [
        (Popup::Bans, "perk_ban_list", ban_count_text(ban_list)),
        (
            Popup::SharedGlobals,
            "shared_globals",
            shared_count_text(disabled_globals),
        ),
    ] {
        ui.horizontal(|ui| {
            let button = Button::new(format!("{}…", tr(title))).min_size(vec2(170.0, 26.0));
            if ui.add(button).clicked() {
                popup.open(ui.ctx());
            }
            ui.weak(summary);
        });
    }

    match Popup::current(ui.ctx()) {
        Some(Popup::Bans) => (ban_popup(ui.ctx(), enabled, ban_list), false),
        Some(Popup::SharedGlobals) => (
            false,
            shared_globals_popup(ui.ctx(), enabled, disabled_globals),
        ),
        None => (false, false),
    }
}

/// Title, summary and hint at the top, a "done" button at the bottom.
/// Also closes on Esc and on clicks outside of it.
fn popup_frame(
    ctx: &Context,
    max_width: f32,
    title: &str,
    summary: String,
    add_contents: impl FnOnce(&mut Ui) -> bool,
) -> bool {
    let frame = Frame::popup(&ctx.style()).inner_margin(14.0);
    let modal = Modal::new(Id::new(title)).frame(frame).show(ctx, |ui| {
        ui.set_width(max_width.min(ctx.screen_rect().width() - 60.0));
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        ui.horizontal(|ui| {
            ui.heading(tr(title));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(summary);
            });
        });
        ui.label(tr(&format!("{title}_hint")));
        ui.separator();
        let changed = add_contents(ui);
        ui.separator();
        // `horizontal` limits the height of the row, the inner layout alone would fill the popup.
        let done = ui
            .horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add(Button::new(tr("perk_popup_done")).min_size(vec2(90.0, 28.0)))
                        .clicked()
                })
                .inner
            })
            .inner;
        (changed, done)
    });
    let (changed, done) = modal.inner;
    if modal.should_close() || done {
        Popup::close(ctx);
    }
    changed
}

fn ban_popup(ctx: &Context, enabled: bool, list: &mut String) -> bool {
    let summary = ban_count_text(list);
    popup_frame(ctx, 840.0, "perk_ban_list", summary, |ui| {
        let mut search: String = ctx
            .data(|data| data.get_temp(Popup::search_id()))
            .unwrap_or_default();
        let search_box = TextEdit::singleline(&mut search)
            .hint_text(tr("perk_search"))
            .margin(vec2(8.0, 6.0))
            .desired_width(f32::INFINITY);
        if ui.add(search_box).changed() {
            ctx.data_mut(|data| data.insert_temp(Popup::search_id(), search.clone()));
        }
        let search = search.trim().to_lowercase();

        // A fixed height keeps the popup from jumping around while searching. It is also the
        // minimum, otherwise the popup takes several frames to grow to its size after opening.
        let height = (ctx.screen_rect().height() - 240.0).clamp(120.0, 520.0);
        ScrollArea::vertical()
            .auto_shrink(false)
            .max_height(height)
            .min_scrolled_height(height)
            .show(ui, |ui| {
                ui.add_enabled_ui(enabled, |ui| ban_popup_perks(ui, list, &search))
                    .inner
            })
            .inner
    })
}

fn ban_popup_perks(ui: &mut Ui, list: &mut String, search: &str) -> bool {
    let matches = |perk: &&Perk| {
        perk.name().to_lowercase().contains(search) || perk.id.to_lowercase().contains(search)
    };
    let recommended: Vec<(&Perk, &str)> = RECOMMENDED_BANS
        .iter()
        .filter_map(|(id, reason)| Some((PERKS.iter().find(|perk| perk.id == *id)?, *reason)))
        .filter(|(perk, _)| matches(perk))
        .collect();
    let others: Vec<&Perk> = PERKS
        .iter()
        .filter(|perk| RECOMMENDED_BANS.iter().all(|(id, _)| *id != perk.id))
        .filter(matches)
        .collect();

    let mut toggled = None;
    if !recommended.is_empty() {
        ui.label(
            RichText::new(tr("perk_ban_recommended"))
                .strong()
                .color(ui.visuals().warn_fg_color),
        );
        for (perk, reason) in &recommended {
            ui.horizontal(|ui| {
                let size = vec2(MIN_TILE_WIDTH, TILE_HEIGHT);
                if perk_tile(ui, perk, size, is_banned(list, perk), &BANNED) {
                    toggled = Some(perk.id);
                }
                ui.add(Label::new(tr(reason)).wrap());
            });
        }
        ui.add_space(8.0);
    }
    if !others.is_empty() {
        ui.strong(tr("perk_ban_others"));
        toggled = toggled.or(perk_tiles(
            ui,
            &others,
            |perk| is_banned(list, perk),
            &BANNED,
        ));
    }
    if recommended.is_empty() && others.is_empty() {
        ui.weak(tr("perk_search_empty"));
    }
    if let Some(id) = toggled {
        let banned = list_contains(list, id);
        list_set(list, id, !banned);
    }

    ui.add_space(8.0);
    toggled.is_some() | id_editor(ui, "perk_ban_list_ids", list)
}

/// The setting stores the globals that are *not* shared, the popup highlights the shared ones.
fn shared_globals_popup(ctx: &Context, enabled: bool, disabled_globals: &mut String) -> bool {
    let summary = shared_count_text(disabled_globals);
    popup_frame(ctx, 620.0, "shared_globals", summary, |ui| {
        let height = (ctx.screen_rect().height() - 200.0).max(120.0);
        ScrollArea::vertical()
            .auto_shrink([false, true])
            .max_height(height)
            .min_scrolled_height(height)
            .show(ui, |ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    let globals: Vec<&Perk> = PERKS
                        .iter()
                        .filter(|perk| GLOBAL_PERKS.contains(&perk.id))
                        .collect();
                    let toggled = perk_tiles(
                        ui,
                        &globals,
                        |perk| !list_contains(disabled_globals, perk.id),
                        &SHARED,
                    );
                    if let Some(id) = toggled {
                        let disabled = list_contains(disabled_globals, id);
                        list_set(disabled_globals, id, !disabled);
                    }
                    ui.add_space(8.0);
                    toggled.is_some() | id_editor(ui, "shared_globals_ids", disabled_globals)
                })
                .inner
            })
            .inner
    })
}

/// Collapsed by default, only needed for perks that are added by other mods.
fn id_editor(ui: &mut Ui, title: &str, list: &mut String) -> bool {
    ui.collapsing(tr(title), |ui| {
        ui.weak(tr(&format!("{title}_hint")));
        ui.add(TextEdit::singleline(list).desired_width(f32::INFINITY))
            .changed()
    })
    .body_returned
    .unwrap_or(false)
}

/// Lays tiles out in equal columns that fill the width. Returns the id of a clicked perk.
fn perk_tiles(
    ui: &mut Ui,
    perks: &[&Perk],
    is_selected: impl Fn(&Perk) -> bool,
    style: &TileStyle,
) -> Option<&'static str> {
    let spacing = ui.spacing().item_spacing.x;
    let width = ui.available_width();
    let columns = ((width + spacing) / (MIN_TILE_WIDTH + spacing))
        .floor()
        .max(1.0);
    let size = vec2((width + spacing) / columns - spacing, TILE_HEIGHT);
    let mut clicked = None;
    for row in perks.chunks(columns as usize) {
        ui.horizontal(|ui| {
            for perk in row {
                if perk_tile(ui, perk, size, is_selected(perk), style) {
                    clicked = Some(perk.id);
                }
            }
        });
    }
    clicked
}

/// Icon and name, clickable as a whole. Returns whether it was clicked.
fn perk_tile(ui: &mut Ui, perk: &Perk, size: Vec2, selected: bool, style: &TileStyle) -> bool {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if !ui.is_rect_visible(rect) {
        return false;
    }
    let visuals = *ui.style().interact(&response);
    let (fill, stroke) = if selected {
        let strength = if response.hovered() { 0.4 } else { 0.25 };
        (
            style.color.gamma_multiply(strength),
            Stroke::new(1.0_f32, style.color),
        )
    } else {
        (visuals.weak_bg_fill, visuals.bg_stroke)
    };
    ui.painter()
        .rect(rect, 4.0, fill, stroke, StrokeKind::Inside);

    let icon_rect =
        Rect::from_center_size(pos2(rect.left() + 18.0, rect.center().y), Vec2::splat(24.0));
    Image::new(ImageSource::Bytes {
        uri: format!("bytes://perks/{}.png", perk.id).into(),
        bytes: Bytes::Static(perk.icon),
    })
    .texture_options(TextureOptions::NEAREST)
    .paint_at(ui, icon_rect);

    let mut text_rect = rect;
    text_rect.min.x = icon_rect.right() + 6.0;
    text_rect.max.x -= 6.0;
    let mut text_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(text_rect)
            .layout(Layout::right_to_left(Align::Center)),
    );
    if selected {
        let mark = RichText::new(style.mark).color(style.color);
        text_ui.add(Label::new(mark).selectable(false));
    }
    let name_color = if selected {
        ui.visuals().strong_text_color()
    } else {
        ui.visuals().widgets.hovered.text_color()
    };
    let name = RichText::new(perk.name()).color(name_color);
    text_ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
        ui.add(Label::new(name).truncate().selectable(false));
    });
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{CentralPanel, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Shape};

    #[test]
    fn list_editing_keeps_other_ids() {
        let mut list = "MOD_PERK,HOMUNCULUS".to_string();
        assert!(!list_contains(&list, "MOD"));
        list_set(&mut list, "HOMUNCULUS", false);
        assert_eq!(list, "MOD_PERK");
        list_set(&mut list, "SHIELD", true);
        assert_eq!(list, "MOD_PERK,SHIELD");
    }

    #[test]
    fn global_perks_match_lua() {
        let lua = include_str!("../../quant.ew/files/core/perk_fns.lua");
        let table = lua.split("local global_perks = {").nth(1).unwrap();
        let mut from_lua: Vec<&str> = table
            .split('}')
            .next()
            .unwrap()
            .lines()
            .filter_map(|line| line.trim().strip_suffix(" = true,"))
            .collect();
        let mut ours = GLOBAL_PERKS.to_vec();
        from_lua.sort();
        ours.sort();
        assert_eq!(ours, from_lua);
    }

    #[test]
    fn perk_ids_and_names_exist() {
        let recommended = RECOMMENDED_BANS.iter().map(|(id, _)| id);
        for id in GLOBAL_PERKS.iter().chain(recommended) {
            assert!(PERKS.iter().any(|perk| perk.id == *id), "{id}");
        }
        for perk in PERKS {
            let key = format!("perk_name_{}", perk.id);
            assert_ne!(tr(&key), key);
        }
    }
    /// Runs one frame, returns the center of every non-empty text on the screen.
    fn run_frame(
        ctx: &Context,
        enabled: bool,
        list: &mut String,
        events: Vec<Event>,
    ) -> Vec<(String, Pos2)> {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000.0, 760.0))),
            events,
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                show_settings(ui, enabled, list, &mut String::new());
            });
        });
        let mut texts = Vec::new();
        for shape in output.shapes {
            if let Shape::Text(text) = shape.shape
                && !text.galley.text().is_empty()
            {
                let center = text.visual_bounding_rect().center();
                texts.push((text.galley.text().to_owned(), center));
            }
        }
        texts
    }

    /// Clicks next to the center of the given text.
    fn click(ctx: &Context, enabled: bool, list: &mut String, text: &str, offset: Vec2) {
        // The popup measures itself, then centers itself. After that it must not move.
        for _ in 0..2 {
            run_frame(ctx, enabled, list, vec![]);
        }
        let texts = run_frame(ctx, enabled, list, vec![]);
        assert!(
            texts == run_frame(ctx, enabled, list, vec![]),
            "popup moved"
        );
        let found = texts.iter().rev().find(|(found, _)| found == text);
        let pos = found.unwrap_or_else(|| panic!("{text} in {texts:?}")).1 + offset;
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        run_frame(ctx, enabled, list, vec![Event::PointerMoved(pos)]);
        run_frame(ctx, enabled, list, vec![button(true)]);
        run_frame(ctx, enabled, list, vec![button(false)]);
    }

    #[test]
    fn ban_popup_interaction() {
        let ctx = Context::default();
        let mut list = String::new();
        let name = tr("perk_name_HOMUNCULUS");
        let beside_name = vec2(75.0, 0.0);

        let open_button = format!("{}…", tr("perk_ban_list"));
        click(&ctx, true, &mut list, &open_button, Vec2::ZERO);
        assert!(Popup::current(&ctx).is_some());

        click(&ctx, true, &mut list, &name, Vec2::ZERO);
        assert_eq!(list, "HOMUNCULUS");
        click(&ctx, false, &mut list, &name, Vec2::ZERO);
        assert_eq!(list, "HOMUNCULUS", "clients can only look");
        click(&ctx, true, &mut list, &name, beside_name);
        assert_eq!(list, "");
        assert!(Popup::current(&ctx).is_some());

        // Clients can close the popup too.
        click(&ctx, false, &mut list, &tr("perk_popup_done"), Vec2::ZERO);
        assert!(Popup::current(&ctx).is_none());

        Popup::Bans.open(&ctx);
        let escape = Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        run_frame(&ctx, true, &mut list, vec![]);
        run_frame(&ctx, true, &mut list, vec![escape]);
        assert!(Popup::current(&ctx).is_none());
    }
}
