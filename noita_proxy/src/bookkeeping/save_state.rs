use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{self, AtomicBool, AtomicU64},
    },
};

use tracing::{error, info, warn};

use crate::net::RunInfo;

pub trait SaveStateEntry: bitcode::Encode + bitcode::DecodeOwned {
    const FILENAME: &'static str;
}

struct SaveStateInner {
    game_started: AtomicBool,
    next_ticket: AtomicU64,
    written: Mutex<Written>,
}

#[derive(Default)]
struct Written {
    /// Tickets below this were taken before the save was reset.
    min_ticket: u64,
    newest: HashMap<&'static str, u64>,
}

/// Taken together with a snapshot of the run, so that a snapshot written by a background thread
/// can't overwrite newer data or bring back a run that was reset in the meantime.
#[derive(Clone, Copy)]
pub(crate) struct SaveTicket(u64);

/// Replaces the file in one step: a crash in the middle leaves the previous contents.
pub(crate) fn write_atomic(path: &Path, data: &[u8]) -> io::Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, data)?;
    fs::rename(&tmp, path)
}

/// Removes only what we write ourselves, the directory may have been picked by the user.
fn remove_save_files(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for path in entries.flatten().map(|entry| entry.path()) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if path.is_file() && (name.ends_with(".bit") || name.ends_with(".bit.tmp")) {
            fs::remove_file(&path).ok();
        }
    }
}

pub(crate) fn load_from<D: SaveStateEntry>(dir: &Path) -> Option<D> {
    let path = dir.join(format!("{}.bit", D::FILENAME));
    let data = fs::read(&path)
        .inspect_err(|err| {
            if err.kind() == io::ErrorKind::NotFound {
                info!("No save for {}, no need to load anything", D::FILENAME)
            } else {
                warn!("Could not read {:?}: {err}", D::FILENAME)
            }
        })
        .ok()?;
    let data = lz4_flex::decompress_size_prepended(&data)
        .inspect_err(|err| warn!("Could not decompress {:?}: {err}", D::FILENAME))
        .ok()?;
    bitcode::decode(&data)
        .inspect_err(|err| error!("Could not decode {:?}: {err}", D::FILENAME))
        .ok()
}

/// Identifies a run on all players' computers. The mod stores it in the game's save.
///
/// The seed can't be used for that, it may be set to a constant.
#[derive(bitcode::Encode, bitcode::Decode)]
pub(crate) struct RunId(pub String);

impl RunId {
    pub fn random() -> Self {
        Self(format!("{:016x}", rand::random::<u64>()))
    }
}

impl SaveStateEntry for RunId {
    const FILENAME: &'static str = "run_id";
}

/// Allows persisting extra run state (like chunks). Cleared between runs.
#[derive(Clone)]
pub struct SaveState {
    inner: Arc<SaveStateInner>,
    path: PathBuf,
}

impl SaveState {
    pub(crate) fn new(path: impl AsRef<Path>) -> Self {
        let path = path.as_ref();
        let has_savestate = path.join(format!("{}.bit", RunInfo::FILENAME)).exists();
        info!("Has savestate: {has_savestate}");
        if !has_savestate {
            // Without a run info there is no run to continue, so anything else in here is either
            // stale or from an older format. bitcode is not self describing, so bumping the run
            // info filename is what keeps old saves from being decoded as the new shapes.
            remove_save_files(path);
        }
        if let Err(err) = fs::create_dir_all(path) {
            error!("Error while creating directories: {err}");
        }
        let path = path.canonicalize().unwrap_or(path.to_path_buf());
        info!("Will save to: {}", path.display());
        Self {
            path,
            inner: Arc::new(SaveStateInner {
                game_started: false.into(),
                next_ticket: 0.into(),
                written: Default::default(),
            }),
        }
    }

    pub(crate) fn ticket(&self) -> SaveTicket {
        SaveTicket(
            self.inner
                .next_ticket
                .fetch_add(1, atomic::Ordering::SeqCst),
        )
    }

    pub(crate) fn game_started(&self) -> bool {
        self.inner.game_started.load(atomic::Ordering::SeqCst)
    }

    pub(crate) fn save<D: SaveStateEntry>(&self, data: &D) {
        self.save_with_ticket(data, self.ticket())
    }

    pub(crate) fn save_with_ticket<D: SaveStateEntry>(&self, data: &D, ticket: SaveTicket) {
        if !self.inner.game_started.load(atomic::Ordering::SeqCst) {
            info!("Skipping save of {}, game not started yet", D::FILENAME);
            return;
        }

        let path = self.path_for_filename(D::FILENAME);
        let encoded = bitcode::encode(data);
        let compressed = lz4_flex::compress_prepend_size(&encoded);
        let mut written = self.inner.written.lock().unwrap();
        let newest = written.newest.get(D::FILENAME).copied().unwrap_or(0);
        if ticket.0 < written.min_ticket || ticket.0 < newest {
            info!("Skipping outdated save of {}", D::FILENAME);
            return;
        }
        match write_atomic(&path, &compressed) {
            Ok(()) => {
                written.newest.insert(D::FILENAME, ticket.0);
                info!("Saved {}", path.display())
            }
            Err(err) => error!("Error while saving to {:?}: {err}", D::FILENAME),
        }
    }

    pub(crate) fn load<D: SaveStateEntry>(&self) -> Option<D> {
        load_from(&self.path)
    }

    pub(crate) fn mark_game_started(&self) {
        self.inner
            .game_started
            .store(true, atomic::Ordering::SeqCst);
    }

    pub(crate) fn reset(&self) {
        let mut written = self.inner.written.lock().unwrap();
        written.min_ticket = self.ticket().0;
        remove_save_files(&self.path);
        fs::create_dir_all(&self.path).ok();
    }

    fn path_for_filename(&self, filename: &str) -> PathBuf {
        self.path.join(format!("{filename}.bit"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustc_hash::FxHashSet;

    fn flags(name: &str) -> FxHashSet<String> {
        FxHashSet::from_iter([name.to_string()])
    }

    #[test]
    fn outdated_and_reset_snapshots_are_not_written() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/target/save_state_test");
        let _ = fs::remove_dir_all(dir);
        fs::create_dir_all(dir).unwrap();
        let unrelated = Path::new(dir).join("notes.txt");
        fs::write(&unrelated, "keep me").unwrap();

        let save = SaveState::new(dir);
        save.mark_game_started();
        let old = save.ticket();
        save.save(&flags("new"));
        save.save_with_ticket(&flags("old"), old);
        assert_eq!(save.load(), Some(flags("new")));

        let before_reset = save.ticket();
        save.reset();
        save.save_with_ticket(&flags("old"), before_reset);
        assert_eq!(save.load::<FxHashSet<String>>(), None);
        assert!(unrelated.exists(), "deleted a file that isn't ours");
    }
}
