//! Thin Tauri shell over `jewel-thief-core`; no game rules live here.

pub mod clock;
pub mod commands;
pub mod persist;
pub mod protocol;
pub mod session;

use tauri::Manager;

/// Command table: (command name, wire arg keys), in handler order.
pub const COMMANDS: &[(&str, &[&str])] = &[
    ("new_game", &[]),
    ("resume_game", &[]),
    ("swap", &["a", "b"]),
    ("tip_off", &[]),
    ("idle_hint", &[]),
    ("next_job", &[]),
    ("snapshot", &[]),
    ("high_scores", &[]),
    ("get_settings", &[]),
    ("set_settings", &["settings"]),
    ("record_play_time", &["seconds"]),
];

/// Build and run the Tauri application.
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            app.manage(std::sync::Mutex::new(session::Session::new(dir)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::new_game,
            commands::resume_game,
            commands::swap,
            commands::tip_off,
            commands::idle_hint,
            commands::next_job,
            commands::snapshot,
            commands::high_scores,
            commands::get_settings,
            commands::set_settings,
            commands::record_play_time,
        ])
        .run(tauri::generate_context!())
        .expect("error while running the Tauri application");
}

#[cfg(test)]
mod tests {
    use super::COMMANDS;
    use std::collections::BTreeSet;
    use std::path::Path;

    #[test]
    fn command_table_matches_commands_json() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../protocol/fixtures");
        let text = std::fs::read_to_string(dir.join("commands.json")).expect("read commands.json");
        let value: serde_json::Value = serde_json::from_str(&text).expect("parse commands.json");
        let entries = value.as_array().expect("commands.json is an array");

        let mut from_file = BTreeSet::new();
        for entry in entries {
            let name = entry["name"].as_str().expect("name").to_string();
            let mut args: Vec<String> = entry["args"]
                .as_array()
                .expect("args")
                .iter()
                .map(|a| a.as_str().expect("arg").to_string())
                .collect();
            args.sort();
            from_file.insert((name, args));

            let result = entry["result"].as_str().expect("result");
            assert!(dir.join(result).is_file(), "missing fixture {result}");
        }

        let from_table: BTreeSet<(String, Vec<String>)> = COMMANDS
            .iter()
            .map(|(name, args)| {
                let mut args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
                args.sort();
                (name.to_string(), args)
            })
            .collect();

        assert_eq!(from_file, from_table);
    }
}
