//! Backups of Noita runs, and swapping them in and out of the game's only save slot.
//!
//! Only the files of the run itself are touched: unlocks and stats are never replaced.

use std::{
    collections::HashSet,
    fs::{self, File},
    hash::Hasher,
    io::{self, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use eyre::{Context, bail};
use serde::{Deserialize, Serialize};
use tracing::{info, warn};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

use super::save_state::{self, RunId, write_atomic};
use crate::net::RunInfo;

/// Everything that belongs to the current run, relative to `save00`.
const RUN_FILES: [&str; 6] = [
    "world",
    "player.xml",
    "player.salakieli",
    "world_state.xml",
    "world_state.salakieli",
    "session_numbers.salakieli",
];
/// For each run, and separately for `Auto` and `Timed`.
const MAX_AUTO_BACKUPS: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Kind {
    /// Asked for by the user. Never removed automatically.
    Manual,
    /// Moved out of the way to make room for another run, so this is where that run lives now.
    /// Never removed automatically.
    Stored,
    /// Only the latest few are kept.
    Auto,
    /// Made while the game is running. Only the latest few are kept.
    Timed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Meta {
    pub kind: Kind,
    pub name: String,
    /// Name of the whole run, the same in all of its backups.
    #[serde(default)]
    pub run_name: String,
    /// Seconds since the unix epoch.
    pub created: u64,
    /// Noita's files are included. Otherwise it's only the host's side of a run.
    pub has_run: bool,
    /// The host's side of the run is included.
    pub has_proxy: bool,
    pub info: RunSummary,
    pub fingerprint: u64,
    pub size: u64,
}

#[derive(Debug, Clone)]
pub(crate) struct Entry {
    pub id: String,
    pub meta: Meta,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct RunSummary {
    /// Set by the mod in every multiplayer run.
    pub run_id: Option<String>,
    pub coop: bool,
    /// Name of the stats file, unique to the run.
    pub session: Option<String>,
    pub seed: Option<String>,
    pub playtime: Option<String>,
    /// The game asks whether to restore it, instead of offering to continue.
    pub is_autosave: bool,
}

/// All backups of one run.
#[derive(Debug, Clone)]
pub(crate) struct Run {
    /// From the newest backup that knows it.
    pub info: RunSummary,
    pub name: String,
    /// Never empty, newest first.
    pub entries: Vec<Entry>,
}

/// `entries` have to be sorted, the result is in the same order.
pub(crate) fn group_by_run(entries: &[Entry]) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    for entry in entries {
        // More than one if this is what connects them, one has the id and the other the session.
        let (same, other) = runs.into_iter().partition(|run: &Run| {
            let mut entries = run.entries.iter();
            let info = &entry.meta.info;
            entries.any(|e| {
                e.meta.info.is_same_run(info) || (e.meta.info.is_unknown() && info.is_unknown())
            })
        });
        runs = other;
        let mut entries: Vec<Entry> = Vec::into_iter(same).flat_map(|run| run.entries).collect();
        entries.push(entry.clone());
        entries.sort_by(|a, b| b.id.cmp(&a.id));
        let find = |get: fn(&RunSummary) -> &Option<String>| {
            entries.iter().find_map(|e| get(&e.meta.info).clone())
        };
        let name = entries
            .iter()
            .map(|e| &e.meta.run_name)
            .find(|name| !name.is_empty())
            .cloned()
            .unwrap_or_default();
        runs.push(Run {
            name,
            info: RunSummary {
                run_id: find(|info| &info.run_id),
                coop: entries.iter().any(|e| e.meta.info.coop),
                session: find(|info| &info.session),
                seed: find(|info| &info.seed),
                playtime: find(|info| &info.playtime),
                is_autosave: entries[0].meta.info.is_autosave,
            },
            entries,
        });
    }
    runs.sort_by(|a, b| b.entries[0].id.cmp(&a.entries[0].id));
    runs
}

impl Run {
    pub fn contains(&self, other: &RunSummary) -> bool {
        self.entries.iter().any(|e| e.meta.info.is_same_run(other))
    }
}

impl RunSummary {
    fn is_unknown(&self) -> bool {
        self.run_id.is_none() && self.session.is_none()
    }

    pub fn is_same_run(&self, other: &Self) -> bool {
        (self.run_id.is_some() && self.run_id == other.run_id)
            || (self.session.is_some() && self.session == other.session)
    }

    /// `adopt_untagged`: the run is from before runs had ids.
    pub fn belongs_to(&self, run_id: &str, adopt_untagged: bool) -> bool {
        match &self.run_id {
            Some(id) => id == run_id,
            None => adopt_untagged && self.coop,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Prepared {
    CanContinue,
    NewRun,
}

/// Which files of a run are in use, other than its backups.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct InUse {
    pub in_game: bool,
    pub host_side: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct SaveLibrary {
    /// Has `save00` in it.
    noita: PathBuf,
    proxy: PathBuf,
    dir: PathBuf,
}

impl SaveLibrary {
    pub fn new(noita: PathBuf, proxy: PathBuf, dir: PathBuf) -> Self {
        Self { noita, proxy, dir }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn save00(&self) -> PathBuf {
        self.noita.join("save00")
    }

    fn old_dir(&self) -> PathBuf {
        self.noita.join("ew_replaced_run")
    }

    fn trash_dir(&self) -> PathBuf {
        self.noita.join("ew_trash")
    }

    /// Cleans up if we were stopped in the middle of something. The game must not be running.
    pub fn recover(&self) -> eyre::Result<()> {
        if self.old_dir().exists() {
            warn!("Replacing the run was interrupted, putting the previous one back");
            self.put_old_back()?;
        }
        remove_any(&self.trash_dir())?;
        for file in fs::read_dir(&self.dir).into_iter().flatten().flatten() {
            if file.path().extension().is_some_and(|ext| ext == "tmp") {
                fs::remove_file(file.path())?;
            }
        }
        Ok(())
    }

    /// `None` if there is nothing to continue.
    pub fn current(&self) -> Option<RunSummary> {
        let save = self.save00();
        // Left behind if the game has crashed, it offers to continue from there.
        let crashed = save.join("world/.autosave").exists();
        let has_run = ["player.xml", "player.salakieli", "world_state.xml"]
            .iter()
            .any(|name| save.join(name).exists());
        if !crashed && !has_run {
            return None;
        }

        let state = fs::read_to_string(save.join("world_state.xml")).unwrap_or_default();
        let mut info = RunSummary {
            run_id: xml_global(&state, "ew_run_id"),
            coop: xml_global(&state, "ew_player_count").is_some(),
            session: xml_attribute(&state, "session_stat_file")
                .and_then(|path| path.rsplit('/').next().map(str::to_owned))
                .filter(|name| !name.is_empty()),
            is_autosave: crashed,
            ..Default::default()
        };
        if crashed
            && let Ok(data) = fs::read(save.join("world/.autosave_world_state"))
            && let Some(state) = decompress_noita(&data)
        {
            info.run_id = binary_global(&state, "ew_run_id");
            info.coop = binary_global(&state, "ew_player_count").is_some();
            info.session = binary_session(&state).or(info.session);
        }
        info.coop |= info.run_id.is_some();
        if let Some(session) = &info.session
            && let Ok(stats) =
                fs::read_to_string(save.join(format!("stats/sessions/{session}_stats.xml")))
        {
            info.seed = xml_attribute(&stats, "world_seed").filter(|seed| seed != "0");
            info.playtime = xml_attribute(&stats, "playtime_str").filter(|time| !time.is_empty());
        }
        Some(info)
    }

    /// When the running game has last saved its progress, which it does every 3 minutes.
    pub fn last_autosave(&self) -> Option<SystemTime> {
        let modified = |name: &str| {
            let path = self.save00().join("world").join(name);
            fs::metadata(path).and_then(|file| file.modified()).ok()
        };
        Some(modified(".autosave_player")?.max(modified(".autosave_world_state")?))
    }

    /// Newest first.
    pub fn entries(&self) -> Vec<Entry> {
        let mut entries: Vec<Entry> = fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|file| {
                let path = file.path();
                if path.extension()? != "ron" || !path.with_extension("zip").exists() {
                    return None;
                }
                let meta = ron::from_str(&fs::read_to_string(&path).ok()?)
                    .inspect_err(|err| warn!("Could not read {}: {err}", path.display()))
                    .ok()?;
                let id = path.file_stem()?.to_str()?.to_owned();
                Some(Entry { id, meta })
            })
            .collect();
        entries.sort_by(|a, b| b.id.cmp(&a.id));
        entries
    }

    fn zip_path(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.zip"))
    }

    fn write_meta(&self, entry: &Entry) -> eyre::Result<()> {
        let data = ron::to_string(&entry.meta)?;
        write_atomic(&self.dir.join(format!("{}.ron", entry.id)), data.as_bytes())?;
        Ok(())
    }

    /// Also protects it from being removed automatically.
    pub fn rename(&self, entry: &Entry, name: String) -> eyre::Result<()> {
        let mut entry = entry.clone();
        entry.meta.name = name;
        entry.meta.kind = Kind::Manual;
        self.write_meta(&entry)
    }

    pub fn rename_run(&self, run: &Run, name: &str) -> eyre::Result<()> {
        for entry in &run.entries {
            let mut entry = entry.clone();
            entry.meta.run_name = name.to_owned();
            self.write_meta(&entry)?;
        }
        Ok(())
    }

    pub fn delete(&self, entry: &Entry) -> eyre::Result<()> {
        // In this order: without the description it isn't listed.
        fs::remove_file(self.dir.join(format!("{}.ron", entry.id)))?;
        fs::remove_file(self.zip_path(&entry.id))?;
        Ok(())
    }

    /// Whether the run is in the game now, and whether the host's side that we have is of it.
    pub fn in_use(&self, run: &Run) -> InUse {
        let current = self.current().filter(|current| run.contains(current));
        let host_side = RunSummary {
            run_id: self.proxy_run_id(),
            ..Default::default()
        };
        InUse {
            in_game: current.is_some(),
            host_side: run.contains(&host_side)
                || current.is_some_and(|current| self.proxy_belongs_to(&current)),
        }
    }

    /// Deletes the run everywhere, not only its backups: what is left in the game or of the host's
    /// side would be stored again by the next lobby.
    pub fn delete_run(&self, run: &Run) -> eyre::Result<()> {
        let in_use = self.in_use(run);
        // The most likely to fail, so it goes first.
        if in_use.in_game {
            self.replace_run(None)?;
            self.empty_trash();
        }
        if in_use.host_side {
            self.delete_proxy_files()?;
        }
        run.entries.iter().try_for_each(|entry| self.delete(entry))
    }

    /// Stores the current run, so that the next lobby and the game start a new one.
    pub fn unload(&self) -> eyre::Result<()> {
        self.backup(Kind::Stored)?;
        self.store_lone_proxy()?;
        self.replace_run(None)?;
        self.empty_trash();
        self.delete_proxy_files()?;
        Ok(())
    }

    fn delete_proxy_files(&self) -> io::Result<()> {
        self.proxy_files().iter().try_for_each(fs::remove_file)
    }

    fn proxy_files(&self) -> Vec<PathBuf> {
        let mut files: Vec<_> = fs::read_dir(&self.proxy)
            .into_iter()
            .flatten()
            .flatten()
            .map(|file| file.path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "bit"))
            .collect();
        files.sort();
        files
    }

    fn proxy_has_run(&self) -> bool {
        save_state::load_from::<RunInfo>(&self.proxy).is_some()
    }

    fn proxy_run_id(&self) -> Option<String> {
        save_state::load_from::<RunId>(&self.proxy).map(|id| id.0)
    }

    /// Whether the host's side that we have is of the run that's in the game now.
    fn proxy_belongs_to(&self, run: &RunSummary) -> bool {
        self.proxy_has_run()
            && match (&run.run_id, self.proxy_run_id()) {
                (Some(run), Some(proxy)) => *run == proxy,
                (None, None) => run.coop,
                _ => false,
            }
    }

    /// Backs up the current run. `None` if there isn't one.
    pub fn backup(&self, kind: Kind) -> eyre::Result<Option<Entry>> {
        let Some(info) = self.current() else {
            return Ok(None);
        };
        let has_proxy = self.proxy_belongs_to(&info);
        self.write_entry(kind, info, true, has_proxy).map(Some)
    }

    /// Keeps the host's side of a run that isn't in the game now and wasn't saved with it.
    fn store_lone_proxy(&self) -> eyre::Result<()> {
        if !self.proxy_has_run()
            || self
                .current()
                .is_some_and(|run| self.proxy_belongs_to(&run))
        {
            return Ok(());
        }
        let run_id = self.proxy_run_id();
        let is_saved = self
            .entries()
            .iter()
            .any(|e| e.meta.has_proxy && run_id.is_some() && e.meta.info.run_id == run_id);
        if !is_saved {
            let info = RunSummary {
                run_id,
                coop: true,
                ..Default::default()
            };
            self.write_entry(Kind::Stored, info, false, true)?;
        }
        Ok(())
    }

    /// Whether a new lobby has to continue the run that the host's side is of, which is the case
    /// if it's in the game now. Otherwise the host's side is stored, so it can be discarded.
    pub fn prepare_host(&self, is_game_running: bool) -> eyre::Result<bool> {
        let keep_run = match self.current() {
            Some(run) => self.proxy_belongs_to(&run),
            // The game doesn't have to have saved yet, the lobby may be created again meanwhile.
            None => is_game_running,
        };
        if keep_run {
            return Ok(true);
        }
        self.store_lone_proxy()?;
        Ok(false)
    }

    fn write_entry(
        &self,
        kind: Kind,
        info: RunSummary,
        has_run: bool,
        has_proxy: bool,
    ) -> eyre::Result<Entry> {
        let mut files = Vec::new();
        if has_run {
            for name in RUN_FILES {
                collect_files(
                    &self.save00().join(name),
                    &format!("noita/{name}"),
                    &mut files,
                )?;
            }
        }
        if has_proxy {
            for path in self.proxy_files() {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                files.push((format!("proxy/{name}"), path.clone()));
            }
        }
        let fingerprint = fingerprint(&files)?;
        let entries = self.entries();

        let entry = if kind != Kind::Manual
            && let Some(same) = entries.iter().find(|e| {
                e.meta.fingerprint == fingerprint
                    // Only a stored one is put back by `prepare`.
                    && !(kind == Kind::Stored && e.meta.kind == Kind::Manual)
            }) {
            // Nothing has changed since then.
            let mut same = same.clone();
            if matches!(same.meta.kind, Kind::Auto | Kind::Timed) && kind == Kind::Stored {
                same.meta.kind = Kind::Stored;
                self.write_meta(&same)?;
            }
            same
        } else {
            fs::create_dir_all(&self.dir)?;
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default();
            let mut id = now.as_millis();
            while self.zip_path(&id.to_string()).exists() {
                id += 1;
            }
            let id = id.to_string();
            let path = self.zip_path(&id);
            let tmp = path.with_extension("tmp");
            let written = write_zip(&tmp, &files).and_then(|()| Ok(fs::rename(&tmp, &path)?));
            if written.is_err() {
                fs::remove_file(&tmp).ok();
            }
            written.wrap_err("could not write the backup")?;
            let run_name = entries
                .iter()
                .find(|e| e.meta.info.is_same_run(&info) && !e.meta.run_name.is_empty())
                .map(|e| e.meta.run_name.clone())
                .unwrap_or_default();
            let entry = Entry {
                id,
                meta: Meta {
                    kind,
                    name: String::new(),
                    run_name,
                    created: now.as_secs(),
                    has_run,
                    has_proxy,
                    info,
                    fingerprint,
                    size: fs::metadata(&path)?.len(),
                },
            };
            self.write_meta(&entry)?;
            info!("Backed up the run to {}", path.display());
            entry
        };

        if kind == Kind::Stored {
            // Superseded.
            for old in &entries {
                if old.id != entry.id
                    && old.meta.kind == Kind::Stored
                    && old.meta.info.is_same_run(&entry.meta.info)
                {
                    if old.meta.has_proxy && !entry.meta.has_proxy {
                        // The only one with the host's side, so it must not be removed later.
                        self.set_kind(old, Kind::Manual)?;
                    } else {
                        self.set_kind(old, Kind::Auto)?;
                    }
                }
            }
        }
        self.remove_old_backups(&entry.id);
        Ok(entry)
    }

    fn set_kind(&self, entry: &Entry, kind: Kind) -> eyre::Result<()> {
        let mut entry = entry.clone();
        entry.meta.kind = kind;
        self.write_meta(&entry)
    }

    fn remove_old_backups(&self, keep: &str) {
        for run in group_by_run(&self.entries()) {
            for kind in [Kind::Auto, Kind::Timed] {
                let same_kind = run.entries.iter().filter(|e| e.meta.kind == kind);
                for entry in same_kind.skip(MAX_AUTO_BACKUPS).filter(|e| e.id != keep) {
                    if let Err(err) = self.delete(entry) {
                        warn!("Could not remove an old backup: {err}");
                    }
                }
            }
        }
    }

    pub fn stored_run(&self, run_id: &str) -> Option<Entry> {
        self.entries().into_iter().find(|e| {
            e.meta.kind == Kind::Stored
                && e.meta.has_run
                && e.meta.info.run_id.as_deref() == Some(run_id)
        })
    }

    /// Makes sure that the game can only continue the run with this id.
    pub fn prepare(&self, run_id: &str, adopt_untagged: bool) -> eyre::Result<Prepared> {
        match self.current() {
            Some(run) if run.belongs_to(run_id, adopt_untagged) => {
                self.backup(Kind::Auto)?;
                return Ok(Prepared::CanContinue);
            }
            Some(_) => {
                self.backup(Kind::Stored)?;
            }
            None => {}
        }
        let prepared = if let Some(entry) = self.stored_run(run_id) {
            let files = self.unpack(&entry)?;
            self.replace_run(Some(&files.join("noita")))?;
            // From now on it's in the game. If it ends there, it must not come back.
            self.set_kind(&entry, Kind::Auto)?;
            Prepared::CanContinue
        } else {
            self.replace_run(None)?;
            Prepared::NewRun
        };
        self.empty_trash();
        Ok(prepared)
    }

    /// Puts the entry in place of the current run, which is stored first.
    pub fn load(&self, entry: &Entry) -> eyre::Result<()> {
        // Unpacked first: storing the current run may remove old backups.
        let files = self.unpack(entry)?;
        self.backup(Kind::Stored)?;
        if entry.meta.has_proxy {
            self.store_lone_proxy()?;
        }
        self.replace_run(entry.meta.has_run.then(|| files.join("noita")).as_deref())?;
        if entry.meta.has_proxy {
            self.delete_proxy_files()?;
            fs::create_dir_all(&self.proxy)?;
            for file in fs::read_dir(files.join("proxy"))? {
                let file = file?;
                fs::copy(file.path(), self.proxy.join(file.file_name()))?;
            }
        }
        self.empty_trash();
        // Re-read: it may have been changed by storing the current run.
        if let Some(entry) = self.entries().iter().find(|e| e.id == entry.id)
            && entry.meta.kind == Kind::Stored
        {
            self.set_kind(entry, Kind::Auto)?;
        }
        Ok(())
    }

    /// Next to the save, so that the files can be moved into it.
    fn unpack(&self, entry: &Entry) -> eyre::Result<PathBuf> {
        let trash = self.trash_dir();
        remove_any(&trash)?;
        let target = trash.join("unpacked");
        fs::create_dir_all(&target)?;
        ZipArchive::new(File::open(self.zip_path(&entry.id))?)?
            .extract(&target)
            .wrap_err("could not unpack the save")?;
        if entry.meta.has_run && !target.join("noita").is_dir() {
            bail!("the save is incomplete");
        }
        Ok(target)
    }

    /// Either replaces the whole run, or leaves it as it was.
    fn replace_run(&self, new: Option<&Path>) -> eyre::Result<()> {
        let save = self.save00();
        let old = self.old_dir();
        remove_any(&old)?;
        fs::create_dir_all(&old)?;
        let result = move_run_files(&save, &old).and_then(|()| match new {
            Some(new) => {
                fs::create_dir_all(&save)?;
                move_run_files(new, &save)
            }
            None => Ok(()),
        });
        if let Err(err) = result {
            self.put_old_back()?;
            return Err(err).wrap_err("could not replace the save, is the game still running?");
        }
        // Not deleted in place: a half deleted run must not be put back by `recover`.
        let trash = self.trash_dir();
        fs::create_dir_all(&trash)?;
        remove_any(&trash.join("replaced"))?;
        fs::rename(&old, trash.join("replaced"))?;
        Ok(())
    }

    fn empty_trash(&self) {
        if let Err(err) = remove_any(&self.trash_dir()) {
            warn!("Could not clean up: {err}");
        }
    }

    fn put_old_back(&self) -> eyre::Result<()> {
        let old = self.old_dir();
        let save = self.save00();
        for name in RUN_FILES {
            if old.join(name).exists() {
                remove_any(&save.join(name))?;
                fs::rename(old.join(name), save.join(name))?;
            }
        }
        remove_any(&old)?;
        Ok(())
    }
}

fn move_run_files(from: &Path, to: &Path) -> io::Result<()> {
    for name in RUN_FILES {
        if from.join(name).exists() {
            fs::rename(from.join(name), to.join(name))?;
        }
    }
    Ok(())
}

fn remove_any(path: &Path) -> io::Result<()> {
    let result = if path.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    match result {
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

fn collect_files(path: &Path, name: &str, files: &mut Vec<(String, PathBuf)>) -> io::Result<()> {
    if path.is_dir() {
        let mut children = fs::read_dir(path)?.collect::<io::Result<Vec<_>>>()?;
        children.sort_by_key(|child| child.file_name());
        for child in children {
            let name = format!("{name}/{}", child.file_name().to_string_lossy());
            collect_files(&child.path(), &name, files)?;
        }
    } else if path.exists() {
        files.push((name.to_owned(), path.to_owned()));
    }
    Ok(())
}

/// The game rewrites some of the files even if nothing was played, those are left out.
fn fingerprint(files: &[(String, PathBuf)]) -> io::Result<u64> {
    let relevant: HashSet<&str> = [
        "noita/player.xml",
        "noita/player.salakieli",
        "noita/world_state.xml",
        "noita/world_state.salakieli",
        "noita/world/.autosave",
        "noita/world/.autosave_player",
        "noita/world/.autosave_world_state",
    ]
    .into();
    #[allow(deprecated)]
    let mut hasher = std::hash::SipHasher::new();
    for (name, path) in files {
        if relevant.contains(name.as_str()) || name.starts_with("proxy/") {
            hasher.write(name.as_bytes());
            hasher.write(&fs::read(path)?);
        }
    }
    Ok(hasher.finish())
}

fn write_zip(path: &Path, files: &[(String, PathBuf)]) -> eyre::Result<()> {
    let mut zip = ZipWriter::new(io::BufWriter::new(File::create(path)?));
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .compression_level(Some(1));
    for (name, path) in files {
        let data = fs::read(path).wrap_err_with(|| format!("could not read {}", path.display()))?;
        zip.start_file(name.as_str(), options)?;
        zip.write_all(&data)?;
    }
    zip.finish()?
        .into_inner()
        .map_err(|err| err.into_error())?
        .sync_all()?;
    Ok(())
}

fn xml_attribute(xml: &str, name: &str) -> Option<String> {
    let start = xml.find(&format!("{name}=\""))? + name.len() + 2;
    let len = xml[start..].find('"')?;
    Some(xml[start..start + len].to_owned())
}

/// Value set with `GlobalsSetValue`.
fn xml_global(xml: &str, key: &str) -> Option<String> {
    let start = xml.find(&format!("key=\"{key}\""))?;
    let end = start + xml[start..].find('>')?;
    xml_attribute(&xml[start..end], "value").filter(|value| !value.is_empty())
}

/// Same as `xml_global` for the autosave. Strings are preceded by their big endian length.
fn binary_global(data: &[u8], key: &str) -> Option<String> {
    let mut pattern = (key.len() as u32).to_be_bytes().to_vec();
    pattern.extend(key.as_bytes());
    let start = data.windows(pattern.len()).position(|w| w == pattern)? + pattern.len();
    let (len, rest) = data[start..].split_first_chunk::<4>()?;
    let value = rest.get(..u32::from_be_bytes(*len) as usize)?;
    String::from_utf8(value.to_vec())
        .ok()
        .filter(|value| !value.is_empty())
}

/// Name of the stats file in the autosave.
fn binary_session(data: &[u8]) -> Option<String> {
    let pattern = b"??STA/sessions/";
    let start = data.windows(pattern.len()).position(|w| w == pattern)? + pattern.len();
    let name: String = data[start..]
        .iter()
        .map(|b| *b as char)
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    (!name.is_empty()).then_some(name)
}

/// Compressed and uncompressed size, then FastLZ level 1.
fn decompress_noita(data: &[u8]) -> Option<Vec<u8>> {
    let (compressed_size, data) = data.split_first_chunk::<4>()?;
    let (size, data) = data.split_first_chunk::<4>()?;
    if compressed_size == size {
        return Some(data.to_vec());
    }
    let size = u32::from_le_bytes(*size) as usize;
    let mut input = data.iter().map(|b| *b as usize);
    let mut out: Vec<u8> = Vec::new();
    let mut is_first = true;
    while let Some(mut op) = input.next() {
        if is_first {
            // The upper bits are the compression level.
            op &= 31;
            is_first = false;
        }
        if op < 32 {
            for _ in 0..=op {
                out.push(input.next()? as u8);
            }
        } else {
            let mut len = op >> 5;
            if len == 7 {
                len += input.next()?;
            }
            let distance = ((op & 31) << 8) + input.next()? + 1;
            let start = out.len().checked_sub(distance)?;
            for i in 0..len + 2 {
                out.push(out[start + i]);
            }
        }
        if out.len() > size {
            return None;
        }
    }
    (out.len() == size).then_some(out)
}

/// Checks all processes, the game may have been started without us.
#[cfg(windows)]
pub(crate) fn is_noita_running() -> bool {
    use std::mem;
    use winapi::um::{
        handleapi::{CloseHandle, INVALID_HANDLE_VALUE},
        tlhelp32::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
            TH32CS_SNAPPROCESS,
        },
    };
    // SAFETY: the entry is a plain struct with its size set, the handle is checked and closed.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return false;
        }
        let mut entry: PROCESSENTRY32W = mem::zeroed();
        entry.dwSize = mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut found = false;
        let mut has_entry = Process32FirstW(snapshot, &mut entry) != 0;
        while has_entry && !found {
            let len = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(0);
            found = is_noita_name(&String::from_utf16_lossy(&entry.szExeFile[..len]));
            has_entry = Process32NextW(snapshot, &mut entry) != 0;
        }
        CloseHandle(snapshot);
        found
    }
}

#[cfg(not(windows))]
pub(crate) fn is_noita_running() -> bool {
    fs::read_dir("/proc")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|process| fs::read_to_string(process.path().join("comm")).ok())
        .any(|name| is_noita_name(name.trim()))
}

fn is_noita_name(name: &str) -> bool {
    name.eq_ignore_ascii_case("noita.exe") || name.eq_ignore_ascii_case("noita_dev.exe")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(name: &str) -> SaveLibrary {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target/save_library_test")
            .join(name);
        remove_any(&dir).unwrap();
        fs::create_dir_all(dir.join("noita/save00/persistent/flags")).unwrap();
        fs::write(dir.join("noita/save00/persistent/flags/unlock"), "1").unwrap();
        SaveLibrary::new(
            dir.join("noita"),
            dir.join("proxy/save_state"),
            dir.join("save_library"),
        )
    }

    fn play(lib: &SaveLibrary, run_id: Option<&str>, session: &str, player: &str) {
        let save = lib.save00();
        for name in RUN_FILES {
            remove_any(&save.join(name)).unwrap();
        }
        fs::create_dir_all(save.join("world")).unwrap();
        fs::write(save.join("world/area_0.bin"), player).unwrap();
        fs::write(save.join("player.xml"), player).unwrap();
        let global = run_id
            .map(|id| format!("<E \r\n key=\"ew_run_id\" \r\n value=\"{id}\" >"))
            .unwrap_or_default();
        fs::write(
            save.join("world_state.xml"),
            format!("<W session_stat_file=\"??STA/sessions/{session}\" >{global}</W>"),
        )
        .unwrap();
    }

    fn player(lib: &SaveLibrary) -> Option<String> {
        let player = fs::read_to_string(lib.save00().join("player.xml")).ok();
        let world = fs::read_to_string(lib.save00().join("world/area_0.bin")).ok();
        assert_eq!(player, world, "files of different runs are mixed");
        player
    }

    fn write_proxy(lib: &SaveLibrary, run_id: &str) {
        let state = save_state::SaveState::new(&lib.proxy);
        state.mark_game_started();
        state.save(&RunInfo { seed: 1 });
        state.save(&RunId(run_id.to_owned()));
    }

    fn kinds(lib: &SaveLibrary) -> Vec<Kind> {
        lib.entries().iter().map(|e| e.meta.kind).collect()
    }

    #[test]
    fn other_run_is_stored_and_comes_back() {
        let lib = setup("swap");
        play(&lib, None, "solo", "solo player");
        assert_eq!(lib.prepare("aa", false).unwrap(), Prepared::NewRun);
        assert_eq!(lib.current(), None);
        assert_eq!(kinds(&lib), [Kind::Stored]);

        play(&lib, Some("aa"), "coop", "coop player");
        assert_eq!(lib.prepare("aa", false).unwrap(), Prepared::CanContinue);
        assert_eq!(player(&lib).unwrap(), "coop player");

        let solo = lib.entries().pop().unwrap();
        lib.load(&solo).unwrap();
        assert_eq!(player(&lib).unwrap(), "solo player");

        assert_eq!(lib.prepare("aa", false).unwrap(), Prepared::CanContinue);
        assert_eq!(player(&lib).unwrap(), "coop player");
        assert!(lib.save00().join("persistent/flags/unlock").exists());
        assert!(!lib.trash_dir().exists() && !lib.old_dir().exists());
    }

    #[test]
    fn run_comes_back_even_if_it_was_backed_up_manually() {
        let lib = setup("manual_then_stored");
        play(&lib, Some("aa"), "coop", "coop player");
        lib.backup(Kind::Manual).unwrap();
        assert_eq!(lib.prepare("bb", false).unwrap(), Prepared::NewRun);
        assert_eq!(lib.prepare("aa", false).unwrap(), Prepared::CanContinue);
        assert_eq!(player(&lib).unwrap(), "coop player");
    }

    #[test]
    fn finished_run_does_not_come_back() {
        let lib = setup("finished");
        play(&lib, Some("aa"), "coop", "coop player");
        lib.prepare("bb", false).unwrap();
        assert_eq!(lib.prepare("aa", false).unwrap(), Prepared::CanContinue);
        // Died.
        lib.replace_run(None).unwrap();
        lib.empty_trash();
        assert_eq!(lib.prepare("aa", false).unwrap(), Prepared::NewRun);
        assert_eq!(player(&lib), None);
    }

    #[test]
    fn only_old_automatic_backups_are_removed() {
        let lib = setup("prune");
        play(&lib, None, "other", "other");
        lib.backup(Kind::Auto).unwrap();
        play(&lib, None, "solo", "manual");
        lib.backup(Kind::Manual).unwrap();
        for i in 0..MAX_AUTO_BACKUPS + 3 {
            play(&lib, None, "solo", &format!("player {i}"));
            lib.backup(Kind::Auto).unwrap();
            lib.backup(Kind::Auto).unwrap();
        }
        let kinds = kinds(&lib);
        // The other run has its own limit.
        assert_eq!(kinds.len(), MAX_AUTO_BACKUPS + 2);
        assert_eq!(kinds[MAX_AUTO_BACKUPS..], [Kind::Manual, Kind::Auto]);
    }

    #[test]
    fn timed_backups_have_their_own_limit() {
        let lib = setup("timed");
        play(&lib, None, "solo", "before");
        lib.backup(Kind::Auto).unwrap();
        for i in 0..MAX_AUTO_BACKUPS + 3 {
            play(&lib, None, "solo", &format!("player {i}"));
            lib.backup(Kind::Timed).unwrap();
        }
        let kinds = kinds(&lib);
        assert_eq!(kinds.len(), MAX_AUTO_BACKUPS + 1);
        assert_eq!(kinds.last(), Some(&Kind::Auto));
    }

    #[test]
    fn host_side_is_saved_and_loaded_with_its_run() {
        let lib = setup("host");
        play(&lib, Some("aa"), "coop", "host player");
        write_proxy(&lib, "aa");
        let host = lib.backup(Kind::Manual).unwrap().unwrap();
        assert!(host.meta.has_proxy);

        // Another run is hosted, but its save isn't in the game anymore.
        write_proxy(&lib, "bb");
        play(&lib, None, "solo", "solo player");
        assert!(!lib.backup(Kind::Auto).unwrap().unwrap().meta.has_proxy);

        lib.load(&host).unwrap();
        assert_eq!(lib.proxy_run_id().as_deref(), Some("aa"));
        assert_eq!(player(&lib).unwrap(), "host player");
        let lone = lib.entries().into_iter().find(|e| !e.meta.has_run).unwrap();
        assert_eq!(lone.meta.info.run_id.as_deref(), Some("bb"));
    }

    #[test]
    fn host_side_is_kept_after_reset() {
        let lib = setup("host_reset");
        play(&lib, Some("aa"), "1", "host");
        write_proxy(&lib, "aa");
        lib.backup(Kind::Stored).unwrap();
        for path in lib.proxy_files() {
            fs::remove_file(path).unwrap();
        }

        lib.backup(Kind::Stored).unwrap();
        let entries = lib.entries();
        assert_eq!(entries.len(), 2);
        let host = entries.iter().find(|e| e.meta.has_proxy).unwrap();
        assert_eq!(host.meta.kind, Kind::Manual);
    }

    #[test]
    fn new_lobby_follows_the_run_in_the_game() {
        let lib = setup("prepare_host");
        assert!(!lib.prepare_host(false).unwrap());
        assert!(lib.entries().is_empty());

        play(&lib, Some("aa"), "1", "host");
        write_proxy(&lib, "aa");
        assert!(lib.prepare_host(false).unwrap());
        assert!(lib.entries().is_empty());

        lib.replace_run(None).unwrap();
        assert!(lib.prepare_host(true).unwrap());

        play(&lib, None, "solo", "solo player");
        assert!(!lib.prepare_host(false).unwrap());
        // Not lost, even though the game's save of that run is gone.
        let entries = lib.entries();
        assert_eq!(entries.len(), 1);
        assert!(entries[0].meta.has_proxy && !entries[0].meta.has_run);
        assert_eq!(player(&lib).unwrap(), "solo player");
    }

    #[test]
    fn deleted_run_does_not_come_back() {
        let lib = setup("delete_current");
        play(&lib, None, "solo", "solo player");
        lib.backup(Kind::Manual).unwrap();
        play(&lib, Some("aa"), "coop", "host");
        write_proxy(&lib, "aa");
        lib.backup(Kind::Auto).unwrap();

        let runs = group_by_run(&lib.entries());
        lib.delete_run(&runs[1]).unwrap();
        assert_eq!(player(&lib).unwrap(), "host");
        assert!(lib.proxy_has_run());

        lib.delete_run(&runs[0]).unwrap();
        assert_eq!(lib.current(), None);
        assert!(lib.save00().join("persistent/flags/unlock").exists());
        assert!(!lib.prepare_host(false).unwrap());
        assert_eq!(lib.prepare("bb", false).unwrap(), Prepared::NewRun);
        assert!(lib.entries().is_empty());
    }

    #[test]
    fn unloaded_run_is_stored_and_can_be_loaded() {
        let lib = setup("unload");
        play(&lib, Some("aa"), "coop", "host");
        write_proxy(&lib, "aa");
        lib.unload().unwrap();
        assert_eq!(lib.current(), None);
        assert!(!lib.proxy_has_run());
        assert!(!lib.prepare_host(false).unwrap());
        assert_eq!(lib.prepare("bb", false).unwrap(), Prepared::NewRun);
        assert_eq!(kinds(&lib), [Kind::Stored]);

        lib.load(&lib.entries()[0]).unwrap();
        assert_eq!(player(&lib).unwrap(), "host");
        assert_eq!(lib.proxy_run_id().as_deref(), Some("aa"));
    }

    #[test]
    fn host_side_of_a_deleted_run_does_not_come_back() {
        let lib = setup("delete_host_side");
        play(&lib, Some("aa"), "coop", "host");
        write_proxy(&lib, "aa");
        lib.backup(Kind::Auto).unwrap();
        play(&lib, None, "solo", "solo player");

        lib.delete_run(&group_by_run(&lib.entries())[0]).unwrap();
        assert!(!lib.prepare_host(false).unwrap());
        assert!(lib.entries().is_empty());
        assert_eq!(player(&lib).unwrap(), "solo player");
    }

    #[test]
    fn untagged_run_is_only_adopted_if_it_is_multiplayer() {
        let solo = RunSummary::default();
        let coop = RunSummary {
            coop: true,
            ..Default::default()
        };
        assert!(!solo.belongs_to("aa", true));
        assert!(coop.belongs_to("aa", true));
        assert!(!coop.belongs_to("aa", false));
    }

    #[test]
    fn interrupted_replacement_is_undone() {
        let lib = setup("interrupted");
        play(&lib, None, "solo", "solo player");
        fs::create_dir_all(lib.old_dir()).unwrap();
        fs::rename(lib.save00().join("world"), lib.old_dir().join("world")).unwrap();
        lib.recover().unwrap();
        assert_eq!(player(&lib).unwrap(), "solo player");
    }

    #[test]
    fn broken_backup_leaves_the_current_run() {
        let lib = setup("broken");
        play(&lib, None, "solo", "old");
        let entry = lib.backup(Kind::Manual).unwrap().unwrap();
        fs::write(lib.zip_path(&entry.id), "garbage").unwrap();
        play(&lib, None, "solo", "new");
        assert!(lib.load(&entry).is_err());
        assert_eq!(player(&lib).unwrap(), "new");
    }

    #[test]
    fn backups_are_grouped_by_run() {
        let lib = setup("group");
        play(&lib, None, "solo", "1");
        lib.backup(Kind::Manual).unwrap();
        play(&lib, Some("aa"), "coop", "2");
        lib.backup(Kind::Manual).unwrap();
        play(&lib, None, "solo", "3");
        lib.backup(Kind::Auto).unwrap();
        // Crashed, so only the id is known.
        play(&lib, Some("aa"), "", "4");
        lib.backup(Kind::Auto).unwrap();

        let runs = group_by_run(&lib.entries());
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].info.run_id.as_deref(), Some("aa"));
        assert_eq!(runs[0].info.session.as_deref(), Some("coop"));
        assert_eq!(runs[1].info.session.as_deref(), Some("solo"));
        assert!(runs.iter().all(|run| run.entries.len() == 2));
        assert!(runs.iter().all(|r| r.entries[0].id > r.entries[1].id));
    }

    #[test]
    fn new_backups_keep_the_name_of_the_run() {
        let lib = setup("run_name");
        play(&lib, None, "solo", "1");
        let first = lib.backup(Kind::Auto).unwrap().unwrap();
        play(&lib, None, "other", "2");
        lib.backup(Kind::Auto).unwrap();
        let runs = group_by_run(&lib.entries());
        lib.rename_run(&runs[1], "my run").unwrap();

        play(&lib, None, "solo", "3");
        lib.backup(Kind::Auto).unwrap();
        lib.delete(&first).unwrap();
        let runs = group_by_run(&lib.entries());
        assert_eq!(runs[0].name, "my run");
        assert_eq!(runs[0].entries.len(), 1);
        assert_eq!(runs[0].entries[0].meta.kind, Kind::Auto);
        assert_eq!(runs[1].name, "");
    }

    #[test]
    fn reads_session_from_autosave() {
        let data = b"\0\0\0\x1e??STA/sessions/20261229-213516\0\0\0\x02";
        assert_eq!(binary_session(data).as_deref(), Some("20261229-213516"));
        assert_eq!(binary_session(b"??STA/sessions/"), None);
    }

    #[test]
    fn reads_run_id_from_autosave() {
        // Literal run, then a match that copies "ew_" from the first key.
        let mut plain = Vec::new();
        for text in ["ew_player_count", "1", "ew_run_id", "00ff"] {
            plain.extend((text.len() as u32).to_be_bytes());
            plain.extend(text.as_bytes());
        }
        let split = 4 + 15 + 4 + 1 + 4;
        let mut data = vec![0; 4];
        data.extend((plain.len() as u32).to_le_bytes());
        data.push(0x20 | (split - 1) as u8);
        data.extend(&plain[..split]);
        data.extend([1 << 5, (split - 4 - 1) as u8]);
        data.push((plain.len() - split - 3 - 1) as u8);
        data.extend(&plain[split + 3..]);

        let out = decompress_noita(&data).unwrap();
        assert_eq!(out, plain);
        assert_eq!(binary_global(&out, "ew_run_id").as_deref(), Some("00ff"));
        assert_eq!(decompress_noita(&data[..data.len() - 1]), None);
    }
}
