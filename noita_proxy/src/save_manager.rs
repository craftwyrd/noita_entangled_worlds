use std::{
    fs,
    ops::Range,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use chrono::{DateTime, Local, NaiveDateTime};
use eframe::egui::{
    Align, Align2, Button, Color32, Context, CursorIcon, DragValue, Key, Label, Layout, RichText,
    ScrollArea, Sense, StrokeKind, TextEdit, Ui, Window,
};
use poll_promise::Promise;
use serde::{Deserialize, Serialize};
use tracing::{error, info};

use crate::{
    bookkeeping::save_library::{
        Entry, Kind, Run, RunSummary, SaveLibrary, group_by_run, is_noita_running,
    },
    lang::{tr, tr_a},
    paths,
};

const RUNNING_CHECK_INTERVAL: Duration = Duration::from_secs(1);
/// Has to fit next to the buttons.
const MAX_NAME_LENGTH: usize = 24;
const NOTE_COLOR: Color32 = Color32::from_rgb(230, 190, 90);

/// The game saves its progress every 3 minutes, there is nothing new to back up in between.
const MIN_TIMED_BACKUP_MINUTES: u32 = 3;
const MAX_TIMED_BACKUP_MINUTES: u32 = 120;
/// Backups are made soon after the game has saved, while the rest of the world still matches.
const AUTOSAVE_AGE: Range<Duration> = Duration::from_secs(2)..Duration::from_secs(20);

/// Backups while the game is running.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TimedBackupSettings {
    pub is_enabled: bool,
    pub minutes: u32,
}

impl Default for TimedBackupSettings {
    fn default() -> Self {
        Self {
            is_enabled: true,
            minutes: 10,
        }
    }
}

impl TimedBackupSettings {
    fn interval(&self) -> Duration {
        Duration::from_secs(u64::from(self.minutes.max(MIN_TIMED_BACKUP_MINUTES)) * 60)
    }
}

/// What the app has to continue with once the files are in place.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum JobDone {
    ReadyToLaunch,
    ReadyToHost {
        /// Otherwise the host's side has to be reset.
        keep_run: bool,
    },
    Loaded,
    BackedUpRunningGame,
    RemovedRun {
        /// The host's side was of that run, so it's gone as well.
        host_side: bool,
    },
    Other,
}

/// UI for `SaveLibrary`. File operations run in the background, one at a time.
pub(crate) struct SaveManager {
    library: Option<SaveLibrary>,
    current: Option<RunSummary>,
    entries: Vec<Entry>,
    runs: Vec<Run>,
    /// One of the backups of the run that is shown in the window. All runs are listed otherwise.
    opened: Option<Entry>,
    job: Option<Promise<Result<JobDone, String>>>,
    message: Option<Result<String, String>>,
    is_open: bool,
    is_noita_running: bool,
    last_running_check: Option<Instant>,
    /// The last backup of the running game, or when it was started.
    last_timed_backup: Instant,
    renaming: Option<(String, String)>,
    /// New name of the opened run.
    renaming_run: Option<String>,
    deleting: Option<String>,
    /// Whether deleting all backups of the opened run has to be confirmed.
    is_deleting_run: bool,
    has_recovered: bool,
    /// The game has no save of the run that was loaded, but it was asked for.
    has_loaded_host_side_only: bool,
}

impl SaveManager {
    pub fn new() -> Self {
        Self {
            library: None,
            current: None,
            entries: Vec::new(),
            runs: Vec::new(),
            opened: None,
            job: None,
            message: None,
            is_open: false,
            is_noita_running: false,
            last_running_check: None,
            last_timed_backup: Instant::now(),
            renaming: None,
            renaming_run: None,
            deleting: None,
            is_deleting_run: false,
            has_recovered: false,
            has_loaded_host_side_only: false,
        }
    }

    /// The path to the game's saves is only known after the mod manager is done.
    pub fn set_paths(&mut self, noita: Option<PathBuf>, proxy: PathBuf) {
        if self.library.is_none()
            && let Some(noita) = noita
        {
            self.library = Some(SaveLibrary::new(
                noita,
                proxy,
                paths::proxy_exe_dir().join("save_library"),
            ));
            self.refresh();
        }
    }

    fn refresh(&mut self) {
        if let Some(library) = &self.library {
            self.current = library.current();
            self.entries = library.entries();
            self.runs = group_by_run(&self.entries);
        }
    }

    pub fn is_busy(&self) -> bool {
        self.job.is_some()
    }

    fn start_job(
        &mut self,
        ctx: &Context,
        job: impl FnOnce(&SaveLibrary) -> eyre::Result<JobDone> + Send + 'static,
    ) {
        if self.is_busy() {
            return;
        }
        self.renaming = None;
        self.renaming_run = None;
        self.deleting = None;
        self.is_deleting_run = false;
        self.start_unnoticed_job(ctx, job);
    }

    /// Doesn't get in the way of what the user is doing in the window.
    fn start_unnoticed_job(
        &mut self,
        ctx: &Context,
        job: impl FnOnce(&SaveLibrary) -> eyre::Result<JobDone> + Send + 'static,
    ) {
        let Some(library) = self.library.clone() else {
            return;
        };
        self.message = None;
        let ctx = ctx.clone();
        self.job = Some(Promise::spawn_thread("save library", move || {
            let result = job(&library).map_err(|err| format!("{err:#}"));
            ctx.request_repaint();
            result
        }));
    }

    /// Call every frame. `save_host_side` is set to have the host's side of the run saved.
    pub fn update(
        &mut self,
        ctx: &Context,
        save_host_side: Option<Arc<AtomicBool>>,
        timed_backup: &TimedBackupSettings,
    ) -> Option<JobDone> {
        let mut done = None;
        if let Some(job) = self.job.take() {
            match job.try_take() {
                Ok(Ok(result)) => {
                    done = Some(result);
                    if result == JobDone::BackedUpRunningGame {
                        self.last_timed_backup = Instant::now();
                    }
                    if result == (JobDone::RemovedRun { host_side: true }) {
                        self.has_loaded_host_side_only = false;
                    }
                    self.refresh();
                }
                Ok(Err(err)) => {
                    error!("Save library: {err}");
                    self.message = Some(Err(err));
                    self.refresh();
                }
                Err(job) => self.job = Some(job),
            }
            return done;
        }

        if self
            .last_running_check
            .is_some_and(|last| last.elapsed() < RUNNING_CHECK_INTERVAL)
            || self.library.is_none()
        {
            return None;
        }
        self.last_running_check = Some(Instant::now());
        let was_running = std::mem::replace(&mut self.is_noita_running, is_noita_running());
        if self.is_noita_running {
            if !was_running {
                self.last_timed_backup = Instant::now();
            }
            if timed_backup.is_enabled
                && self.last_timed_backup.elapsed() >= timed_backup.interval()
                && self.has_just_autosaved()
            {
                info!("Backing up the run while the game is running");
                self.start_unnoticed_job(ctx, move |library| {
                    save_host_side_now(save_host_side);
                    library.backup(Kind::Timed)?;
                    Ok(JobDone::BackedUpRunningGame)
                });
            }
            return None;
        }
        if !self.has_recovered {
            self.has_recovered = true;
            self.start_job(ctx, |library| {
                library.recover()?;
                Ok(JobDone::Other)
            });
        } else if was_running {
            info!("The game was closed, backing up the run");
            self.start_job(ctx, move |library| {
                save_host_side_now(save_host_side);
                library.backup(Kind::Auto)?;
                Ok(JobDone::Other)
            });
        }
        None
    }

    fn has_just_autosaved(&self) -> bool {
        self.library
            .as_ref()
            .and_then(|library| library.last_autosave()?.elapsed().ok())
            .is_some_and(|age| AUTOSAVE_AGE.contains(&age))
    }

    /// Returns `false` if there is nothing to do, and the game can be started right away.
    pub fn prepare_launch(&mut self, ctx: &Context, run_id: String, adopt_untagged: bool) -> bool {
        // Can't touch the files then. The mod checks the run as well.
        if self.library.is_none() || run_id.is_empty() || is_noita_running() {
            return false;
        }
        self.start_job(ctx, move |library| {
            let prepared = library.prepare(&run_id, adopt_untagged)?;
            info!("Prepared the save: {prepared:?}");
            Ok(JobDone::ReadyToLaunch)
        });
        true
    }

    /// Returns `false` if the save isn't known, so there is nothing to decide.
    pub fn prepare_host(&mut self, ctx: &Context) -> bool {
        if self.library.is_none() {
            return false;
        }
        let is_forced = self.has_loaded_host_side_only;
        self.start_job(ctx, move |library| {
            let keep_run = is_forced || library.prepare_host(is_noita_running())?;
            info!("Hosting, continues the previous run: {keep_run}");
            Ok(JobDone::ReadyToHost { keep_run })
        });
        true
    }

    pub fn show_status(&self, ui: &mut Ui) {
        if self.is_busy() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(tr("saves_working"));
            });
        }
        match &self.message {
            Some(Ok(text)) => {
                ui.colored_label(Color32::LIGHT_GREEN, text);
            }
            Some(Err(err)) => {
                ui.colored_label(
                    Color32::LIGHT_RED,
                    tr_a("saves_error", &[arg("error", err)]),
                );
            }
            None => {}
        }
    }

    /// Tells what to click in the game's menu.
    pub fn show_launch_hint(&self, ui: &mut Ui, run_id: &str, adopt_untagged: bool) {
        if self.library.is_none() || run_id.is_empty() {
            return;
        }
        let is_current = self
            .current
            .as_ref()
            .is_some_and(|run| run.belongs_to(run_id, adopt_untagged));
        let stored = self.entries.iter().find(|e| {
            e.meta.kind == Kind::Stored
                && e.meta.has_run
                && e.meta.info.run_id.as_deref() == Some(run_id)
        });
        let run = if is_current {
            self.current.as_ref()
        } else {
            stored.map(|e| &e.meta.info)
        };
        ui.label(match run {
            Some(run) if run.is_autosave => tr("saves_hint_restore"),
            Some(_) => tr("saves_hint_continue"),
            None => tr("saves_hint_new_game"),
        });
        if !is_current && self.current.is_some() {
            ui.colored_label(NOTE_COLOR, tr("saves_hint_will_store"));
        }
    }

    /// Part of the main screen.
    pub fn show_panel(&mut self, ui: &mut Ui) {
        if self.library.is_none() {
            ui.label(tr("saves_not_found"));
            return;
        }
        self.show_current(ui);
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            self.backup_button(ui);
            self.unload_button(ui);
            if ui
                .button(format!("{} ({})", tr("saves_open"), self.runs.len()))
                .clicked()
            {
                self.refresh();
                self.opened = None;
                self.renaming_run = None;
                self.is_deleting_run = false;
                self.is_open = true;
            }
        });
        if !self.is_open {
            self.show_status(ui);
        }
    }

    fn show_current(&self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("saves_current"));
            match &self.current {
                Some(run) => {
                    run_tag(ui, run, false);
                    ui.label(details(run));
                }
                None => {
                    ui.weak(tr("saves_none"));
                }
            }
        });
    }

    fn backup_button(&mut self, ui: &mut Ui) {
        let enabled = self.current.is_some() && !self.is_noita_running && !self.is_busy();
        let button = ui.add_enabled(enabled, Button::new(tr("saves_backup_now")));
        let button = if self.is_noita_running {
            button.on_disabled_hover_text(tr("saves_close_game_first"))
        } else {
            button
        };
        if button.clicked() {
            self.start_job(ui.ctx(), |library| {
                library.backup(Kind::Manual)?;
                Ok(JobDone::Other)
            });
        }
    }

    fn unload_button(&mut self, ui: &mut Ui) {
        let enabled = self.current.is_some() && !self.is_noita_running && !self.is_busy();
        let button = ui
            .add_enabled(enabled, Button::new(tr("saves_unload")))
            .on_hover_text(tr("saves_unload_desc"));
        let button = if self.is_noita_running {
            button.on_disabled_hover_text(tr("saves_close_game_first"))
        } else {
            button
        };
        if button.clicked() {
            self.start_job(ui.ctx(), |library| {
                if is_noita_running() {
                    eyre::bail!(tr("saves_close_game_first"));
                }
                library.unload()?;
                Ok(JobDone::RemovedRun { host_side: true })
            });
        }
    }

    pub fn show_window(&mut self, ctx: &Context, timed_backup: &mut TimedBackupSettings) {
        let mut is_open = self.is_open;
        Window::new(tr("saves_title"))
            .open(&mut is_open)
            .collapsible(false)
            .default_size([640.0, 460.0])
            .pivot(Align2::CENTER_CENTER)
            .default_pos(ctx.screen_rect().center())
            .show(ctx, |ui| {
                ui.group(|ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        self.show_current(ui);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button(tr("saves_open_folder")).clicked() {
                                self.edit(|library| open_folder(library.dir()));
                            }
                            self.unload_button(ui);
                            self.backup_button(ui);
                        });
                    });
                });
                ui.horizontal(|ui| {
                    ui.checkbox(&mut timed_backup.is_enabled, tr("saves_timed"));
                    ui.add_enabled(
                        timed_backup.is_enabled,
                        DragValue::new(&mut timed_backup.minutes)
                            .range(MIN_TIMED_BACKUP_MINUTES..=MAX_TIMED_BACKUP_MINUTES),
                    );
                    ui.label(tr("saves_timed_minutes"));
                });
                if self.is_noita_running {
                    ui.colored_label(NOTE_COLOR, tr("saves_close_game_first"));
                }
                self.show_status(ui);
                ui.add_space(4.0);

                let opened = self.opened.as_ref().and_then(|opened| {
                    let mut runs = self.runs.iter();
                    runs.find(|run| {
                        run.info.is_same_run(&opened.meta.info)
                            || run.entries.iter().any(|e| e.id == opened.id)
                    })
                });
                match opened.cloned() {
                    Some(run) => self.show_run(ui, &run),
                    None => {
                        self.opened = None;
                        self.show_runs(ui);
                    }
                }
            });
        // Closed with a button inside of the window otherwise.
        self.is_open &= is_open;
    }

    fn show_runs(&mut self, ui: &mut Ui) {
        ScrollArea::vertical()
            .id_salt("runs")
            .auto_shrink(false)
            .show(ui, |ui| {
                if self.runs.is_empty() {
                    ui.weak(tr("saves_empty"));
                }
                for run in &self.runs {
                    let card = ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        self.show_run_card(ui, run);
                    });
                    let card = card
                        .response
                        .interact(Sense::click())
                        .on_hover_cursor(CursorIcon::PointingHand);
                    if card.hovered() {
                        let stroke = ui.visuals().widgets.hovered.fg_stroke;
                        ui.painter()
                            .rect_stroke(card.rect, 2.0, stroke, StrokeKind::Inside);
                    }
                    if card.clicked() {
                        self.opened = Some(run.entries[0].clone());
                    }
                }
            });
    }

    fn show_run_card(&self, ui: &mut Ui, run: &Run) {
        ui.horizontal(|ui| {
            self.show_run_title(ui, run);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let count = run.entries.len().to_string();
                let text = tr_a("saves_run_backups", &[arg("count", &count)]);
                ui.label(format!("{text}  >"));
            });
        });
        let last = time_ago(run.entries[0].meta.created);
        let last = tr_a("saves_last_backup", &[arg("time", &last)]);
        let mut parts = Vec::new();
        if !run.name.is_empty() {
            parts.push(run_started(&run.info));
        }
        parts.push(details(&run.info));
        parts.push(last);
        parts.retain(|part| !part.is_empty());
        ui.weak(parts.join("  "));
        let names: Vec<_> = run
            .entries
            .iter()
            .map(|e| e.meta.name.as_str())
            .filter(|name| !name.is_empty())
            .collect();
        if !names.is_empty() {
            ui.add(Label::new(names.join(" / ")).truncate());
        }
    }

    fn show_run_title(&self, ui: &mut Ui, run: &Run) {
        let is_host = run.entries.iter().any(|e| e.meta.has_proxy);
        run_tag(ui, &run.info, is_host);
        if run.name.is_empty() {
            ui.strong(run_started(&run.info));
        } else {
            ui.strong(&run.name);
        }
        if self.is_current(run) {
            ui.colored_label(NOTE_COLOR, tr("saves_run_current"));
        }
    }

    fn is_current(&self, run: &Run) -> bool {
        self.current
            .as_ref()
            .is_some_and(|current| run.contains(current))
    }

    /// Also deletes the current save if it's of this run.
    fn delete_run(&mut self, ctx: &Context, run: &Run) {
        let run = run.clone();
        self.start_job(ctx, move |library| {
            let in_use = library.in_use(&run);
            if (in_use.in_game || in_use.host_side) && is_noita_running() {
                eyre::bail!(tr("saves_close_game_first"));
            }
            library.delete_run(&run)?;
            Ok(JobDone::RemovedRun {
                host_side: in_use.host_side,
            })
        });
    }

    fn show_run(&mut self, ui: &mut Ui, run: &Run) {
        let is_current = self.is_current(run);
        ui.horizontal(|ui| {
            if ui.button(format!("< {}", tr("saves_back"))).clicked() {
                self.opened = None;
                self.renaming = None;
                self.renaming_run = None;
                self.deleting = None;
                self.is_deleting_run = false;
            }
            if let Some(name) = &mut self.renaming_run {
                match name_edit(ui, name) {
                    NameEdit::Editing => {}
                    NameEdit::Cancelled => self.renaming_run = None,
                    NameEdit::Done(name) => {
                        self.renaming_run = None;
                        self.edit(|library| library.rename_run(run, &name));
                    }
                }
            } else {
                self.show_run_title(ui, run);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !self.is_deleting_run {
                    let desc = if is_current {
                        "saves_delete_run_current_desc"
                    } else {
                        "saves_delete_run_desc"
                    };
                    self.is_deleting_run = ui
                        .add_enabled(!self.is_busy(), Button::new(tr("saves_delete_run")))
                        .on_hover_text(tr(desc))
                        .clicked();
                    let button = Button::new(tr("saves_rename_run"));
                    if ui.add_enabled(!self.is_busy(), button).clicked() {
                        self.renaming_run = Some(run.name.clone());
                    }
                    return;
                }
                if ui.button(tr("saves_cancel")).clicked() {
                    self.is_deleting_run = false;
                }
                let count = run.entries.len().to_string();
                let key = if is_current {
                    "saves_delete_run_current_confirm"
                } else {
                    "saves_delete_run_confirm"
                };
                let text = tr_a(key, &[arg("count", &count)]);
                let button = Button::new(RichText::new(text).color(Color32::LIGHT_RED));
                if ui.add_enabled(!self.is_busy(), button).clicked() {
                    self.delete_run(ui.ctx(), run);
                }
            });
        });
        let mut parts = Vec::new();
        if !run.name.is_empty() {
            parts.push(run_started(&run.info));
        }
        if let Some(seed) = &run.info.seed {
            parts.push(tr_a("saves_seed", &[arg("seed", seed)]));
        }
        if !parts.is_empty() {
            ui.weak(parts.join("  "));
        }
        ui.weak(tr("saves_auto_desc"));
        ui.add_space(4.0);
        ScrollArea::vertical()
            .id_salt("backups")
            .auto_shrink(false)
            .show(ui, |ui| {
                for entry in &run.entries {
                    self.show_entry(ui, run, entry);
                }
            });
    }

    fn show_entry(&mut self, ui: &mut Ui, run: &Run, entry: &Entry) {
        // Nothing is left of the run in the library without it.
        let is_last = run.entries.len() == 1;
        let meta = &entry.meta;
        let can_change = !self.is_busy();
        ui.group(|ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        kind_tag(ui, meta.kind);
                        if let Some((id, name)) = &mut self.renaming
                            && *id == entry.id
                        {
                            match name_edit(ui, name) {
                                NameEdit::Editing => {}
                                NameEdit::Cancelled => self.renaming = None,
                                NameEdit::Done(name) => {
                                    self.renaming = None;
                                    if name != meta.name {
                                        self.edit(|library| library.rename(entry, name));
                                    }
                                }
                            }
                        } else if meta.name.is_empty() {
                            ui.strong(date_time(meta.created));
                            ui.weak(time_ago(meta.created));
                        } else {
                            ui.strong(&meta.name);
                            ui.weak(date_time(meta.created));
                        }
                    });
                    let mut parts = Vec::new();
                    if let Some(time) = &meta.info.playtime {
                        parts.push(tr_a("saves_playtime", &[arg("time", time)]));
                    }
                    parts.push(format!("{:.1} MB", meta.size as f64 / 1e6));
                    if meta.has_proxy {
                        parts.push(tr("saves_has_world"));
                    }
                    ui.weak(parts.join("  "));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if self.deleting.as_ref() == Some(&entry.id) {
                        if ui.button(tr("saves_cancel")).clicked() {
                            self.deleting = None;
                        }
                        let key = if is_last && self.is_current(run) {
                            "saves_delete_current_confirm"
                        } else {
                            "saves_delete_confirm"
                        };
                        let text = RichText::new(tr(key)).color(Color32::LIGHT_RED);
                        if ui.add_enabled(can_change, Button::new(text)).clicked() {
                            self.deleting = None;
                            if is_last {
                                self.delete_run(ui.ctx(), run);
                            } else {
                                self.edit(|library| library.delete(entry));
                            }
                        }
                        return;
                    }
                    let button = Button::new(tr("saves_delete"));
                    if ui.add_enabled(can_change, button).clicked() {
                        self.deleting = Some(entry.id.clone());
                    }
                    let button = Button::new(tr("saves_rename"));
                    if ui.add_enabled(can_change, button).clicked() {
                        self.renaming = Some((entry.id.clone(), meta.name.clone()));
                    }
                    let can_load = can_change && !self.is_noita_running;
                    if ui
                        .add_enabled(can_load, Button::new(tr("saves_load")))
                        .on_hover_text(tr("saves_load_desc"))
                        .clicked()
                    {
                        let entry = entry.clone();
                        self.has_loaded_host_side_only = !entry.meta.has_run;
                        self.start_job(ui.ctx(), move |library| {
                            if is_noita_running() {
                                eyre::bail!(tr("saves_close_game_first"));
                            }
                            library.load(&entry)?;
                            Ok(JobDone::Loaded)
                        });
                    }
                });
            });
        });
    }

    /// For quick changes.
    fn edit(&mut self, change: impl FnOnce(&SaveLibrary) -> eyre::Result<()>) {
        if let Some(library) = &self.library {
            self.message = change(library).err().map(|err| Err(format!("{err:#}")));
            self.refresh();
        }
    }

    pub fn show_loaded_message(&mut self) {
        let is_autosave = self.current.as_ref().is_some_and(|run| run.is_autosave);
        let key = if is_autosave {
            "saves_loaded_autosave"
        } else {
            "saves_loaded"
        };
        self.message = Some(Ok(tr(key)));
    }

    /// Don't quit in the middle of moving the files.
    pub fn finish(&mut self) {
        if let Some(job) = self.job.take() {
            let _ = job.block_and_take();
        }
    }
}

/// Waits until it's done, unless there is a problem with it.
fn save_host_side_now(request: Option<Arc<AtomicBool>>) {
    if let Some(request) = request {
        request.store(true, Ordering::Relaxed);
        let start = Instant::now();
        while request.load(Ordering::Relaxed) && start.elapsed().as_secs() < 5 {
            thread::sleep(Duration::from_millis(20));
        }
    }
}

fn open_folder(dir: &Path) -> eyre::Result<()> {
    fs::create_dir_all(dir)?;
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    Command::new(program).arg(dir).spawn()?;
    Ok(())
}

fn arg<'a>(name: &str, value: &str) -> (String, fluent_templates::fluent_bundle::FluentValue<'a>) {
    (name.to_owned(), value.to_owned().into())
}

fn run_tag(ui: &mut Ui, run: &RunSummary, is_host: bool) {
    let (text, color) = if is_host {
        (tr("saves_tag_host"), Color32::from_rgb(120, 200, 255))
    } else if run.coop {
        (tr("saves_tag_coop"), Color32::from_rgb(120, 200, 255))
    } else {
        (tr("saves_tag_solo"), Color32::from_rgb(160, 210, 140))
    };
    ui.colored_label(color, text);
}

enum NameEdit {
    Editing,
    Cancelled,
    Done(String),
}

fn name_edit(ui: &mut Ui, name: &mut String) -> NameEdit {
    let edit = ui.add(
        TextEdit::singleline(name)
            .desired_width(180.0)
            .char_limit(MAX_NAME_LENGTH),
    );
    if !edit.lost_focus() {
        edit.request_focus();
        NameEdit::Editing
    } else if ui.input(|i| i.key_pressed(Key::Escape)) {
        NameEdit::Cancelled
    } else {
        NameEdit::Done(name.trim().to_owned())
    }
}

fn kind_tag(ui: &mut Ui, kind: Kind) {
    let (key, color) = match kind {
        Kind::Manual => ("saves_kind_manual", Color32::from_rgb(160, 210, 140)),
        Kind::Stored => ("saves_kind_stored", NOTE_COLOR),
        Kind::Auto => ("saves_kind_auto", Color32::GRAY),
        Kind::Timed => ("saves_kind_timed", Color32::from_rgb(190, 160, 230)),
    };
    ui.colored_label(color, tr(key));
}

/// The game names the stats file after the local time when the run was started.
fn run_started(run: &RunSummary) -> String {
    let time = run
        .session
        .as_ref()
        .and_then(|session| NaiveDateTime::parse_from_str(session, "%Y%m%d-%H%M%S").ok());
    match time {
        Some(time) => {
            let time = time.format("%Y-%m-%d %H:%M").to_string();
            tr_a("saves_run_started", &[arg("time", &time)])
        }
        None => tr("saves_run_unknown"),
    }
}

fn date_time(seconds: u64) -> String {
    DateTime::from_timestamp(seconds as i64, 0)
        .map(|time| time.with_timezone(&Local))
        .map(|time| time.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_default()
}

fn details(run: &RunSummary) -> String {
    let mut parts = Vec::new();
    if let Some(time) = &run.playtime {
        parts.push(tr_a("saves_playtime", &[arg("time", time)]));
    }
    if let Some(seed) = &run.seed {
        parts.push(tr_a("saves_seed", &[arg("seed", seed)]));
    }
    parts.join("  ")
}

fn time_ago(created: u64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let minutes = now.saturating_sub(created) / 60;
    let (key, count) = match minutes {
        0 => return tr("saves_just_now"),
        1..60 => ("saves_minutes_ago", minutes),
        60..1440 => ("saves_hours_ago", minutes / 60),
        _ => ("saves_days_ago", minutes / 1440),
    };
    tr_a(key, &[arg("count", &count.to_string())])
}
