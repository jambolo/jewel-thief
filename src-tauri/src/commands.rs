//! Tauri command wrappers; each delegates to exactly one `Session` method.

use std::sync::{Mutex, MutexGuard};

use jewel_thief_core::{Cell, Snapshot};
use tauri::State;

use crate::clock;
use crate::protocol::{Hint, ScoreEntry, Settings, SwapResult, TipOffResult};
use crate::session::Session;

fn lock<'a>(state: &'a State<'_, Mutex<Session>>) -> Result<MutexGuard<'a, Session>, String> {
    state.lock().map_err(|_| "state lock poisoned".to_string())
}

#[tauri::command]
pub fn new_game(state: State<'_, Mutex<Session>>) -> Result<Snapshot, String> {
    Ok(lock(&state)?.new_game(clock::random_seed()))
}

#[tauri::command]
pub fn resume_game(state: State<'_, Mutex<Session>>) -> Result<Option<Snapshot>, String> {
    Ok(lock(&state)?.resume_game())
}

#[tauri::command]
pub fn swap(state: State<'_, Mutex<Session>>, a: Cell, b: Cell) -> Result<SwapResult, String> {
    lock(&state)?.swap(a, b, clock::now_iso8601())
}

#[tauri::command]
pub fn tip_off(state: State<'_, Mutex<Session>>) -> Result<TipOffResult, String> {
    lock(&state)?.tip_off()
}

#[tauri::command]
pub fn idle_hint(state: State<'_, Mutex<Session>>) -> Result<Option<Hint>, String> {
    Ok(lock(&state)?.idle_hint())
}

#[tauri::command]
pub fn next_job(state: State<'_, Mutex<Session>>) -> Result<Snapshot, String> {
    lock(&state)?.next_job()
}

#[tauri::command]
pub fn snapshot(state: State<'_, Mutex<Session>>) -> Result<Option<Snapshot>, String> {
    Ok(lock(&state)?.snapshot())
}

#[tauri::command]
pub fn high_scores(state: State<'_, Mutex<Session>>) -> Result<Vec<ScoreEntry>, String> {
    Ok(lock(&state)?.high_scores())
}

#[tauri::command]
pub fn get_settings(state: State<'_, Mutex<Session>>) -> Result<Settings, String> {
    Ok(lock(&state)?.get_settings())
}

#[tauri::command]
pub fn set_settings(state: State<'_, Mutex<Session>>, settings: Settings) -> Result<Settings, String> {
    Ok(lock(&state)?.set_settings(settings))
}

#[tauri::command]
pub fn record_play_time(state: State<'_, Mutex<Session>>, seconds: u64) -> Result<Option<Snapshot>, String> {
    Ok(lock(&state)?.record_play_time(seconds))
}
