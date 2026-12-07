//! Command behaviour over a data directory; no Tauri types.

use crate::persist;
use crate::protocol::{Hint, ScoreEntry, Settings, SwapResult, TipOffResult};
use jewel_thief_core::{Cell, GameState, Phase, Snapshot};
use std::path::PathBuf;

const NO_GAME: &str = "no game in progress";

pub struct Session {
    dir: PathBuf,
    game: Option<GameState>,
}

impl Session {
    pub fn new(dir: PathBuf) -> Session {
        Session { dir, game: None }
    }

    #[cfg(test)]
    fn with_game(dir: PathBuf, game: GameState) -> Session {
        Session { dir, game: Some(game) }
    }

    fn autosave(&self) {
        if let Some(game) = &self.game
            && game.phase() != Phase::GameOver
            && let Err(e) = persist::write_save(&self.dir, game)
        {
            eprintln!("failed to write save: {e}");
        }
    }

    fn finish_game(&self, date: String) -> Option<usize> {
        let game = self.game.as_ref()?;
        let mut entries = persist::load_scores(&self.dir);
        let rank = persist::insert_score(
            &mut entries,
            ScoreEntry {
                take: game.take(),
                jobs_completed: game.stats().jobs_completed,
                date,
            },
        );
        if let Err(e) = persist::write_scores(&self.dir, &entries) {
            eprintln!("failed to write scores: {e}");
        }
        if let Err(e) = persist::delete_save(&self.dir) {
            eprintln!("failed to delete save: {e}");
        }
        rank
    }

    pub fn new_game(&mut self, seed: u64) -> Snapshot {
        let game = GameState::new(seed);
        let snapshot = game.snapshot();
        self.game = Some(game);
        self.autosave();
        snapshot
    }

    pub fn resume_game(&mut self) -> Option<Snapshot> {
        let game = persist::load_save(&self.dir)?;
        let snapshot = game.snapshot();
        self.game = Some(game);
        Some(snapshot)
    }

    pub fn swap(&mut self, a: Cell, b: Cell, date: String) -> Result<SwapResult, String> {
        let game = self.game.as_mut().ok_or_else(|| NO_GAME.to_string())?;
        let script = game.swap(a, b).map_err(|e| e.to_string())?;
        let high_score_rank = if game.phase() == Phase::GameOver {
            self.finish_game(date)
        } else {
            self.autosave();
            None
        };
        Ok(SwapResult { script, high_score_rank })
    }

    pub fn tip_off(&mut self) -> Result<TipOffResult, String> {
        let game = self.game.as_mut().ok_or_else(|| NO_GAME.to_string())?;
        let t = game.tip_off().map_err(|e| e.to_string())?;
        let snapshot = game.snapshot();
        self.autosave();
        Ok(TipOffResult {
            a: t.a,
            b: t.b,
            cost: t.cost,
            snapshot,
        })
    }

    pub fn idle_hint(&self) -> Option<Hint> {
        let game = self.game.as_ref()?;
        if game.phase() != Phase::Playing {
            return None;
        }
        game.hint().map(|(a, b)| Hint { a, b })
    }

    pub fn next_job(&mut self) -> Result<Snapshot, String> {
        let game = self.game.as_mut().ok_or_else(|| NO_GAME.to_string())?;
        let snapshot = game.next_job().map_err(|e| e.to_string())?;
        self.autosave();
        Ok(snapshot)
    }

    pub fn snapshot(&self) -> Option<Snapshot> {
        self.game.as_ref().map(|g| g.snapshot())
    }

    pub fn high_scores(&self) -> Vec<ScoreEntry> {
        persist::load_scores(&self.dir)
    }

    pub fn get_settings(&self) -> Settings {
        persist::load_settings(&self.dir)
    }

    pub fn set_settings(&self, settings: Settings) -> Settings {
        if let Err(e) = persist::write_settings(&self.dir, &settings) {
            eprintln!("failed to write settings: {e}");
        }
        settings
    }

    pub fn record_play_time(&mut self, seconds: u64) -> Option<Snapshot> {
        let game = self.game.as_mut()?;
        let ms = game.stats().time_played_ms.saturating_add(seconds.saturating_mul(1000));
        game.set_time_played_ms(ms);
        let snapshot = game.snapshot();
        self.autosave();
        Some(snapshot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{IdleTipOff, Motion};

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("jewel-thief-test-{}-session-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn patched(seed: u64, phase: &str) -> GameState {
        let mut v = serde_json::to_value(GameState::new(seed)).unwrap();
        v["phase"] = serde_json::json!(phase);
        serde_json::from_value(v).unwrap()
    }

    fn js<T: serde::Serialize>(t: &T) -> serde_json::Value {
        serde_json::to_value(t).unwrap()
    }

    fn phase_of(s: &Session) -> Phase {
        s.game.as_ref().unwrap().phase()
    }

    #[test]
    fn new_game_saves() {
        let dir = temp_dir("new_game_saves");
        let mut s = Session::new(dir.clone());
        let snap = s.new_game(4);
        assert!(dir.join("save.json").exists());
        assert!(persist::load_save(&dir).unwrap() == *s.game.as_ref().unwrap());
        assert_eq!(js(&snap), js(&s.game.as_ref().unwrap().snapshot()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn resume_without_save() {
        let dir = temp_dir("resume_without_save");
        let mut s = Session::with_game(dir.clone(), GameState::new(4));
        assert!(s.resume_game().is_none());
        assert!(*s.game.as_ref().unwrap() == GameState::new(4));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn resume_job_complete() {
        let dir = temp_dir("resume_job_complete");
        persist::write_save(&dir, &patched(4, "jobComplete")).unwrap();
        let mut s = Session::new(dir.clone());
        let snap = s.resume_game().unwrap();
        assert!(snap.phase == Phase::JobComplete);
        assert!(phase_of(&s) == Phase::JobComplete);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn no_game_errors() {
        let dir = temp_dir("no_game_errors");
        let mut s = Session::new(dir.clone());
        let date = "d".to_string();
        assert_eq!(
            s.swap(Cell::new(0, 0), Cell::new(1, 0), date).err(),
            Some("no game in progress".to_string())
        );
        assert_eq!(s.tip_off().err(), Some("no game in progress".to_string()));
        assert_eq!(s.next_job().err(), Some("no game in progress".to_string()));
        assert!(s.snapshot().is_none());
        assert!(s.idle_hint().is_none());
        assert!(s.record_play_time(3).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn swap_errors() {
        let dir = temp_dir("swap_errors");
        let mut s = Session::with_game(dir.clone(), GameState::new(4));
        let e = s.swap(Cell::new(0, 0), Cell::new(2, 2), "d".into()).err();
        assert_eq!(e, Some("cells are not adjacent".to_string()));
        let mut s = Session::with_game(dir.clone(), patched(4, "gameOver"));
        let e = s.swap(Cell::new(0, 0), Cell::new(1, 0), "d".into()).err();
        assert_eq!(e, Some("game is not in play".to_string()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn legal_swap_autosaves() {
        let dir = temp_dir("legal_swap_autosaves");
        let game = GameState::new(4);
        let (a, b) = game.hint().unwrap();
        let mut s = Session::with_game(dir.clone(), game);
        let r = s.swap(a, b, "d".into()).unwrap();
        assert!(r.high_score_rank.is_none());
        assert!(persist::load_save(&dir).unwrap() == *s.game.as_ref().unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn idle_hint_by_phase() {
        let dir = temp_dir("idle_hint_by_phase");
        let game = GameState::new(4);
        let expected = game.hint().unwrap();
        let s = Session::with_game(dir.clone(), game);
        let h = s.idle_hint().unwrap();
        assert!((h.a, h.b) == expected);
        assert!(
            Session::with_game(dir.clone(), patched(4, "jobComplete"))
                .idle_hint()
                .is_none()
        );
        assert!(Session::with_game(dir.clone(), patched(4, "gameOver")).idle_hint().is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn record_play_time_accumulates() {
        let dir = temp_dir("record_play_time_accumulates");
        let mut s = Session::with_game(dir.clone(), GameState::new(4));
        s.record_play_time(3).unwrap();
        s.record_play_time(3).unwrap();
        assert_eq!(s.game.as_ref().unwrap().stats().time_played_ms, 6000);
        assert_eq!(persist::load_save(&dir).unwrap().stats().time_played_ms, 6000);

        let dir2 = temp_dir("record_play_time_game_over");
        let mut s = Session::with_game(dir2.clone(), patched(4, "gameOver"));
        assert!(s.record_play_time(3).is_some());
        assert_eq!(s.game.as_ref().unwrap().stats().time_played_ms, 3000);
        assert!(!dir2.join("save.json").exists());
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&dir2);
    }

    #[test]
    fn end_to_end_game_over() {
        let dir = temp_dir("end_to_end_game_over");
        let date = "2026-01-01T00:00:00Z";
        let mut s = Session::new(dir.clone());
        s.new_game(4);
        let mut rank = None;
        let mut over = false;
        for _ in 0..5000 {
            match phase_of(&s) {
                Phase::Playing => {
                    let (a, b) = s.game.as_ref().unwrap().find_legal_move().unwrap();
                    let r = s.swap(a, b, date.to_string()).unwrap();
                    if phase_of(&s) == Phase::GameOver {
                        rank = r.high_score_rank;
                        over = true;
                        break;
                    }
                }
                Phase::JobComplete => {
                    s.next_job().unwrap();
                }
                Phase::GameOver => unreachable!(),
            }
        }
        assert!(over);
        assert_eq!(rank, Some(0));
        assert!(!dir.join("save.json").exists());
        let scores = s.high_scores();
        let game = s.game.as_ref().unwrap();
        assert_eq!(scores.len(), 1);
        assert_eq!(scores[0].take, game.take());
        assert_eq!(scores[0].jobs_completed, game.stats().jobs_completed);
        assert_eq!(scores[0].date, date);
        assert!(s.snapshot().unwrap().phase == Phase::GameOver);
        s.record_play_time(5);
        assert!(!dir.join("save.json").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn settings_and_scores() {
        let dir = temp_dir("settings_and_scores");
        let s = Session::new(dir.clone());
        assert_eq!(js(&s.get_settings()), js(&Settings::default()));
        let custom = Settings {
            motion: Motion::Reduced,
            idle_tip_off: IdleTipOff::Off,
        };
        assert_eq!(js(&s.set_settings(custom.clone())), js(&custom));
        assert_eq!(js(&s.get_settings()), js(&custom));
        assert!(s.high_scores().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tip_off_and_next_job() {
        let dir = temp_dir("tip_off_and_next_job");
        let mut s = Session::with_game(dir.clone(), GameState::new(4));
        assert_eq!(s.next_job().err(), Some("job is not complete".to_string()));
        let r = s.tip_off().unwrap();
        assert_eq!(js(&r.snapshot), js(&s.snapshot().unwrap()));
        assert!(dir.join("save.json").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
