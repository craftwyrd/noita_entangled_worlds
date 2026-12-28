use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

use serde::{Deserialize, Serialize};
use tracing::error;

use crate::{
    app::AppSavedState, audio_settings::AudioSettings, paths::Paths,
    player_settings::PlayerAppearance,
};

use super::save_state::write_atomic;

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Settings {
    pub color: PlayerAppearance,
    pub app: AppSavedState,
    pub audio: AudioSettings,
    pub paths: Paths,
}

impl Settings {
    pub fn load(path: &Path) -> io::Result<Settings> {
        let mut file = File::open(path)?;
        let mut s = String::new();
        let _ = file.read_to_string(&mut s);
        let settings = ron::from_str::<Settings>(&s).unwrap_or_else(|err| {
            let mut bad = path.as_os_str().to_owned();
            bad.push(".bad");
            error!("Could not parse settings, keeping them as {bad:?}: {err}");
            let _ = fs::copy(path, bad);
            Settings::default()
        });
        Ok(settings)
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let settings = ron::to_string(&self).unwrap();
        write_atomic(path, settings.as_bytes())
    }
}
