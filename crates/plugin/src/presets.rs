//! Preset library for the browser: factory presets plus user presets saved as JSON files.

use filmsynth_engine::preset::{factory, io, Preset};
use std::path::PathBuf;

pub struct Entry {
    pub preset: Preset,
    pub user: bool,
}

/// Where user presets live: `<data dir>/FilmSynth/Presets`.
pub fn user_dir() -> Option<PathBuf> {
    let base = if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
    }?;
    Some(base.join("FilmSynth").join("Presets"))
}

pub fn load_library() -> Vec<Entry> {
    let mut v: Vec<Entry> = factory::all()
        .into_iter()
        .map(|preset| Entry {
            preset,
            user: false,
        })
        .collect();
    if let Some(dir) = user_dir() {
        if let Ok(rd) = std::fs::read_dir(dir) {
            let mut user: Vec<Entry> = rd
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|e| e == "json"))
                .filter_map(|p| std::fs::read_to_string(p).ok())
                .filter_map(|s| io::from_json(&s).ok())
                .map(|mut preset| {
                    preset.category = "User".into();
                    Entry { preset, user: true }
                })
                .collect();
            user.sort_by(|a, b| a.preset.name.cmp(&b.preset.name));
            v.extend(user);
        }
    }
    v
}

/// Save `p` under `name` in the user preset folder; returns the file written.
pub fn save_user(p: &Preset, name: &str) -> Result<PathBuf, String> {
    let dir = user_dir().ok_or("no user data directory")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == ' ' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let path = dir.join(format!("{}.json", file.trim()));
    let mut p = p.clone();
    p.name = name.trim().to_string();
    p.category = "User".into();
    std::fs::write(&path, io::to_json(&p)).map_err(|e| e.to_string())?;
    Ok(path)
}

/// Categories in library order, without duplicates.
pub fn categories(lib: &[Entry]) -> Vec<String> {
    let mut c: Vec<String> = Vec::new();
    for e in lib {
        if !c.contains(&e.preset.category) {
            c.push(e.preset.category.clone());
        }
    }
    c
}
