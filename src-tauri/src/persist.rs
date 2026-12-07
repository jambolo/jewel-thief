//! Persistence: save game, high scores and settings files in the app data dir.

use crate::protocol::{ScoreEntry, Settings};
use jewel_thief_core::GameState;
use serde_json::{Value, json};
use std::io;
use std::path::Path;

/// Version written to, and required of, every persisted file.
pub const FILE_VERSION: u32 = 1;

const SAVE_FILE: &str = "save.json";
const SCORES_FILE: &str = "scores.json";
const SETTINGS_FILE: &str = "settings.json";
const MAX_SCORES: usize = 10;

/// Read a file as JSON and return it only if its `version` is the supported one.
fn read_versioned(dir: &Path, name: &str) -> Option<Value> {
    let text = std::fs::read_to_string(dir.join(name)).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    if value.get("version")?.as_u64()? == u64::from(FILE_VERSION) {
        Some(value)
    } else {
        None
    }
}

/// Write JSON atomically: temp file, then rename over the target.
fn write_atomic(dir: &Path, name: &str, value: &Value) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("{name}.tmp"));
    let bytes = serde_json::to_vec(value).map_err(io::Error::other)?;
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, dir.join(name))
}

pub fn load_save(dir: &Path) -> Option<GameState> {
    let value = read_versioned(dir, SAVE_FILE)?;
    serde_json::from_value(value.get("game")?.clone()).ok()
}

pub fn write_save(dir: &Path, game: &GameState) -> io::Result<()> {
    let game = serde_json::to_value(game).map_err(io::Error::other)?;
    write_atomic(dir, SAVE_FILE, &json!({ "version": FILE_VERSION, "game": game }))
}

pub fn delete_save(dir: &Path) -> io::Result<()> {
    match std::fs::remove_file(dir.join(SAVE_FILE)) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

pub fn load_scores(dir: &Path) -> Vec<ScoreEntry> {
    read_versioned(dir, SCORES_FILE)
        .and_then(|v| serde_json::from_value(v.get("entries")?.clone()).ok())
        .unwrap_or_default()
}

pub fn write_scores(dir: &Path, entries: &[ScoreEntry]) -> io::Result<()> {
    let entries = serde_json::to_value(entries).map_err(io::Error::other)?;
    write_atomic(dir, SCORES_FILE, &json!({ "version": FILE_VERSION, "entries": entries }))
}

pub fn load_settings(dir: &Path) -> Settings {
    read_versioned(dir, SETTINGS_FILE)
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

pub fn write_settings(dir: &Path, settings: &Settings) -> io::Result<()> {
    let mut value = serde_json::to_value(settings).map_err(io::Error::other)?;
    if let Value::Object(map) = &mut value {
        map.insert("version".to_string(), json!(FILE_VERSION));
    }
    write_atomic(dir, SETTINGS_FILE, &value)
}

/// Insert into a table sorted by take descending (max 10). Returns the index if placed.
pub fn insert_score(entries: &mut Vec<ScoreEntry>, entry: ScoreEntry) -> Option<usize> {
    let index = entries.iter().take_while(|e| e.take >= entry.take).count();
    if index >= MAX_SCORES {
        return None;
    }
    entries.insert(index, entry);
    entries.truncate(MAX_SCORES);
    Some(index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{IdleTipOff, Motion};
    use std::path::PathBuf;

    fn fresh_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("jewel-thief-test-{}-{}", std::process::id(), name));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn cleanup(dir: &Path) {
        let _ = std::fs::remove_dir_all(dir);
    }

    fn entry(take: u64, jobs: u32) -> ScoreEntry {
        ScoreEntry {
            take,
            jobs_completed: jobs,
            date: "2026-01-01".to_string(),
        }
    }

    fn read_json(dir: &Path, name: &str) -> Value {
        serde_json::from_str(&std::fs::read_to_string(dir.join(name)).unwrap()).unwrap()
    }

    #[test]
    fn save_round_trips() {
        let dir = fresh_dir("save_round_trips");
        let game = GameState::new(42);
        write_save(&dir, &game).unwrap();
        assert_eq!(load_save(&dir), Some(game));
        let v = read_json(&dir, "save.json");
        assert_eq!(v["version"], 1);
        assert!(v.get("game").is_some());
        cleanup(&dir);
    }

    #[test]
    fn load_save_defaults_when_missing_corrupt_or_wrong_version() {
        let dir = fresh_dir("load_save_defaults");
        assert_eq!(load_save(&dir), None);
        let game = serde_json::to_value(GameState::new(1)).unwrap();
        let cases = [
            "not json".to_string(),
            json!({"version": 2, "game": game}).to_string(),
            json!({"game": game}).to_string(),
            json!({"version": 1, "game": {}}).to_string(),
        ];
        for body in cases {
            std::fs::write(dir.join("save.json"), body).unwrap();
            assert_eq!(load_save(&dir), None);
        }
        cleanup(&dir);
    }

    #[test]
    fn delete_save_is_ok_when_absent() {
        let dir = fresh_dir("delete_save");
        delete_save(&dir).unwrap();
        write_save(&dir, &GameState::new(3)).unwrap();
        delete_save(&dir).unwrap();
        assert!(!dir.join("save.json").exists());
        assert_eq!(load_save(&dir), None);
        cleanup(&dir);
    }

    #[test]
    fn scores_round_trip_and_envelope() {
        let dir = fresh_dir("scores_round_trip");
        let entries = vec![entry(500, 3), entry(100, 1)];
        write_scores(&dir, &entries).unwrap();
        assert_eq!(load_scores(&dir), entries);
        assert_eq!(
            read_json(&dir, "scores.json"),
            json!({"version": 1, "entries": [
                {"take": 500, "jobsCompleted": 3, "date": "2026-01-01"},
                {"take": 100, "jobsCompleted": 1, "date": "2026-01-01"},
            ]})
        );
        cleanup(&dir);
    }

    #[test]
    fn settings_round_trip_and_envelope() {
        let dir = fresh_dir("settings_round_trip");
        let settings = Settings {
            motion: Motion::Reduced,
            idle_tip_off: IdleTipOff::Off,
        };
        write_settings(&dir, &settings).unwrap();
        assert_eq!(load_settings(&dir), settings);
        assert_eq!(
            read_json(&dir, "settings.json"),
            json!({"version": 1, "motion": "reduced", "idleTipOff": "off"})
        );
        cleanup(&dir);
    }

    #[test]
    fn loads_default_on_missing_corrupt_or_wrong_version() {
        let dir = fresh_dir("loads_default");
        assert!(load_scores(&dir).is_empty());
        assert_eq!(load_settings(&dir), Settings::default());
        std::fs::write(dir.join("scores.json"), "not json").unwrap();
        std::fs::write(dir.join("settings.json"), "not json").unwrap();
        assert!(load_scores(&dir).is_empty());
        assert_eq!(load_settings(&dir), Settings::default());
        std::fs::write(
            dir.join("scores.json"),
            json!({"version": 2, "entries": [{"take": 1, "jobsCompleted": 1, "date": "d"}]}).to_string(),
        )
        .unwrap();
        std::fs::write(
            dir.join("settings.json"),
            json!({"version": 2, "motion": "reduced", "idleTipOff": "off"}).to_string(),
        )
        .unwrap();
        assert!(load_scores(&dir).is_empty());
        assert_eq!(load_settings(&dir), Settings::default());
        cleanup(&dir);
    }

    #[test]
    fn write_creates_missing_dir_and_leaves_no_tmp() {
        let base = fresh_dir("write_creates_dir");
        let dir = base.join("a").join("b");
        write_save(&dir, &GameState::new(5)).unwrap();
        write_scores(&dir, &[entry(1, 1)]).unwrap();
        write_settings(&dir, &Settings::default()).unwrap();
        let names: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names.len(), 3);
        assert!(names.iter().all(|n| !n.ends_with(".tmp")));
        cleanup(&base);
    }

    #[test]
    fn insert_score_orders_ties_and_truncates() {
        let mut t = Vec::new();
        assert_eq!(insert_score(&mut t, entry(100, 1)), Some(0));
        assert_eq!(insert_score(&mut t, entry(300, 2)), Some(0));
        assert_eq!(insert_score(&mut t, entry(100, 3)), Some(2));
        assert_eq!(t[1].jobs_completed, 1);
        assert_eq!(t[2].jobs_completed, 3);
        let mut full: Vec<ScoreEntry> = (0..10).map(|i| entry(1000 - i * 100, 1)).collect();
        assert_eq!(insert_score(&mut full, entry(550, 9)), Some(5));
        assert_eq!(full.len(), 10);
        assert_eq!(full[5].jobs_completed, 9);
        assert_eq!(full[9].take, 200);
    }

    #[test]
    fn insert_score_rejects_low_entry_when_full() {
        let mut full: Vec<ScoreEntry> = (0..10).map(|i| entry(1000 - i * 100, 1)).collect();
        let before = full.clone();
        assert_eq!(insert_score(&mut full, entry(50, 2)), None);
        assert_eq!(full, before);
        assert_eq!(insert_score(&mut full, entry(100, 2)), None);
        assert_eq!(full, before);
    }
}
