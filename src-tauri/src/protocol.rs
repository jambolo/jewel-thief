//! Wire types exchanged with the web front end (camelCase JSON).

use jewel_thief_core::{Cell, MoveScript, Snapshot};
use serde::{Deserialize, Serialize};

/// Result of a swap: the move script and the high-score rank, if any.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SwapResult {
    pub script: MoveScript,
    pub high_score_rank: Option<usize>,
}

/// Result of buying a tip-off.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TipOffResult {
    pub a: Cell,
    pub b: Cell,
    pub cost: u64,
    pub snapshot: Snapshot,
}

/// A suggested swap.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Hint {
    pub a: Cell,
    pub b: Cell,
}

/// Motion preference.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Motion {
    #[default]
    System,
    Reduced,
    Full,
}

/// Idle tip-off preference.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum IdleTipOff {
    #[default]
    On,
    Off,
}

/// User settings.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub motion: Motion,
    pub idle_tip_off: IdleTipOff,
}

/// One high-score table entry.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ScoreEntry {
    pub take: u64,
    pub jobs_completed: u32,
    pub date: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use jewel_thief_core::{Board, Cell, ClearCause, Color, FallMove, GameState, Phase, Snapshot, Stats, Step, Stone, Wave};

    #[test]
    fn settings_default_wire_shape() {
        assert_eq!(
            serde_json::to_value(Settings::default()).unwrap(),
            serde_json::json!({"motion":"system","idleTipOff":"on"})
        );
    }

    #[test]
    fn swap_result_serializes_null_rank() {
        let result = SwapResult {
            script: MoveScript {
                lead: vec![],
                waves: vec![],
                tail: vec![],
                snapshot: GameState::new(1).snapshot(),
            },
            high_score_rank: None,
        };
        let value = serde_json::to_value(&result).unwrap();
        assert_eq!(value.get("highScoreRank"), Some(&serde_json::Value::Null));
        assert!(value.get("script").is_some());
    }

    fn fixture(name: &str) -> serde_json::Value {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../protocol/fixtures")
            .join(name);
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    fn board() -> Board {
        let mut board = GameState::new(7).snapshot().board;
        board.set(Cell::new(0, 0), Some(Stone::Charged(Color::Ruby)));
        board.set(Cell::new(1, 0), Some(Stone::MasterKey));
        board
    }

    fn snapshot(phase: Phase) -> Snapshot {
        let mut snap = GameState::new(7).snapshot();
        snap.board = board();
        snap.phase = phase;
        snap.job = 3;
        snap.take = 4200;
        snap.haul = 1500;
        snap.haul_target = 2000;
        snap.stats = Stats {
            moves: 12,
            take: 4200,
            jobs_completed: 2,
            stones_taken: 96,
            longest_chain: 4,
            charged_made: 2,
            keys_made: 1,
            time_played_ms: 123_456,
        };
        snap
    }

    fn script() -> MoveScript {
        let (a, b) = (Cell::new(2, 3), Cell::new(3, 3));
        MoveScript {
            lead: vec![Step::Swap { a, b }, Step::Revert { a, b }],
            waves: vec![
                Wave {
                    chain: 1,
                    steps: vec![
                        Step::Clear {
                            cause: ClearCause::Match,
                            cells: vec![a, b, Cell::new(4, 3)],
                        },
                        Step::Detonate { cell: Cell::new(0, 0) },
                        Step::Unlock {
                            cell: Cell::new(1, 0),
                            color: Color::Sapphire,
                        },
                        Step::Create {
                            cell: Cell::new(4, 3),
                            special: Stone::Charged(Color::Emerald),
                        },
                        Step::Fall {
                            moves: vec![FallMove {
                                from: Cell::new(4, 2),
                                to: Cell::new(4, 3),
                            }],
                        },
                        Step::Spawn {
                            cells: vec![Cell::new(4, 0)],
                            colors: vec![Color::Topaz],
                        },
                        Step::Score {
                            raw: 300,
                            gain: 300,
                            take: 4200,
                            haul: 1500,
                            chain: 1,
                        },
                    ],
                },
                Wave {
                    chain: 2,
                    steps: vec![
                        Step::Clear {
                            cause: ClearCause::Keys,
                            cells: vec![Cell::new(5, 5)],
                        },
                        Step::Score {
                            raw: 100,
                            gain: 200,
                            take: 4400,
                            haul: 1700,
                            chain: 2,
                        },
                    ],
                },
            ],
            tail: vec![Step::JobComplete, Step::GameOver],
            snapshot: snapshot(Phase::Playing),
        }
    }

    fn swap_result() -> SwapResult {
        let mut script = script();
        script.tail = vec![Step::GameOver];
        script.snapshot = snapshot(Phase::GameOver);
        SwapResult {
            script,
            high_score_rank: Some(2),
        }
    }

    fn tip_off_result() -> TipOffResult {
        TipOffResult {
            a: Cell::new(2, 3),
            b: Cell::new(3, 3),
            cost: 500,
            snapshot: snapshot(Phase::Playing),
        }
    }

    fn hint() -> Hint {
        Hint {
            a: Cell::new(2, 3),
            b: Cell::new(3, 3),
        }
    }

    fn settings() -> Settings {
        Settings {
            motion: Motion::Reduced,
            idle_tip_off: IdleTipOff::Off,
        }
    }

    fn scores() -> Vec<ScoreEntry> {
        [(9000, 5), (4200, 2), (800, 1)]
            .into_iter()
            .map(|(take, jobs_completed)| ScoreEntry {
                take,
                jobs_completed,
                date: "2026-12-06T12:00:00Z".to_string(),
            })
            .collect()
    }

    fn check<T>(built: T, file: &str)
    where
        T: Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        assert_eq!(serde_json::to_value(&built).unwrap(), fixture(file));
        assert_eq!(serde_json::from_value::<T>(fixture(file)).unwrap(), built);
    }

    #[test]
    fn fixture_script() {
        check(script(), "script.json");
    }

    #[test]
    fn fixture_snapshot_playing() {
        check(snapshot(Phase::Playing), "snapshot-playing.json");
    }

    #[test]
    fn fixture_snapshot_job_complete() {
        check(snapshot(Phase::JobComplete), "snapshot-job-complete.json");
    }

    #[test]
    fn fixture_snapshot_game_over() {
        check(snapshot(Phase::GameOver), "snapshot-game-over.json");
    }

    #[test]
    fn fixture_swap_result() {
        check(swap_result(), "swap-result.json");
    }

    #[test]
    fn fixture_tip_off_result() {
        check(tip_off_result(), "tip-off-result.json");
    }

    #[test]
    fn fixture_hint() {
        check(hint(), "hint.json");
    }

    #[test]
    fn fixture_settings() {
        check(settings(), "settings.json");
    }

    #[test]
    fn fixture_scores() {
        check(scores(), "scores.json");
    }
}
