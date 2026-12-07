//! Move scripts: the ordered record of everything a swap caused.

use crate::board::{Board, Cell, Color, Stone};
use crate::game::Snapshot;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FallMove {
    pub from: Cell,
    pub to: Cell,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ClearCause {
    Match,
    Blast,
    Unlock,
    Keys,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Step {
    Swap {
        a: Cell,
        b: Cell,
    },
    Revert {
        a: Cell,
        b: Cell,
    },
    Clear {
        cause: ClearCause,
        cells: Vec<Cell>,
    },
    Detonate {
        cell: Cell,
    },
    Unlock {
        cell: Cell,
        color: Color,
    },
    Create {
        cell: Cell,
        special: Stone,
    },
    Fall {
        moves: Vec<FallMove>,
    },
    Spawn {
        cells: Vec<Cell>,
        colors: Vec<Color>,
    },
    Score {
        raw: u64,
        gain: u64,
        take: u64,
        haul: u64,
        chain: u32,
    },
    JobComplete,
    GameOver,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wave {
    pub chain: u32,
    pub steps: Vec<Step>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveScript {
    pub lead: Vec<Step>,
    pub waves: Vec<Wave>,
    pub tail: Vec<Step>,
    pub snapshot: Snapshot,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayError {
    OutOfBounds(Cell),
    ClearEmpty(Cell),
    FallFromEmpty(Cell),
    FallOntoOccupied(Cell),
    SpawnOntoOccupied(Cell),
    CreateOntoOccupied(Cell),
    SpawnLengthMismatch,
}

impl std::fmt::Display for ReplayError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReplayError::OutOfBounds(c) => write!(f, "cell ({}, {}) is out of bounds", c.col, c.row),
            ReplayError::ClearEmpty(c) => write!(f, "cleared empty cell ({}, {})", c.col, c.row),
            ReplayError::FallFromEmpty(c) => write!(f, "fall from empty cell ({}, {})", c.col, c.row),
            ReplayError::FallOntoOccupied(c) => write!(f, "fall onto occupied cell ({}, {})", c.col, c.row),
            ReplayError::SpawnOntoOccupied(c) => write!(f, "spawn onto occupied cell ({}, {})", c.col, c.row),
            ReplayError::CreateOntoOccupied(c) => write!(f, "create onto occupied cell ({}, {})", c.col, c.row),
            ReplayError::SpawnLengthMismatch => write!(f, "spawn cells and colors differ in length"),
        }
    }
}

impl std::error::Error for ReplayError {}

/// Replay a script onto a copy of `before`, returning the resulting board.
pub fn replay(before: &Board, script: &MoveScript) -> Result<Board, ReplayError> {
    let mut board = *before;
    for step in &script.lead {
        apply_step(&mut board, step)?;
    }
    for wave in &script.waves {
        for step in &wave.steps {
            apply_step(&mut board, step)?;
        }
    }
    for step in &script.tail {
        apply_step(&mut board, step)?;
    }
    Ok(board)
}

fn check_bounds(cell: Cell) -> Result<(), ReplayError> {
    if cell.in_bounds() {
        Ok(())
    } else {
        Err(ReplayError::OutOfBounds(cell))
    }
}

fn apply_step(board: &mut Board, step: &Step) -> Result<(), ReplayError> {
    match step {
        Step::Swap { a, b } | Step::Revert { a, b } => {
            check_bounds(*a)?;
            check_bounds(*b)?;
            board.swap(*a, *b);
        }
        Step::Clear { cells, .. } => {
            for &cell in cells {
                check_bounds(cell)?;
                if board.get(cell).is_none() {
                    return Err(ReplayError::ClearEmpty(cell));
                }
                board.set(cell, None);
            }
        }
        Step::Detonate { cell } | Step::Unlock { cell, .. } => check_bounds(*cell)?,
        Step::Create { cell, special } => {
            check_bounds(*cell)?;
            if board.get(*cell).is_some() {
                return Err(ReplayError::CreateOntoOccupied(*cell));
            }
            board.set(*cell, Some(*special));
        }
        Step::Fall { moves } => {
            for m in moves {
                check_bounds(m.from)?;
                check_bounds(m.to)?;
                let Some(stone) = board.get(m.from) else {
                    return Err(ReplayError::FallFromEmpty(m.from));
                };
                if board.get(m.to).is_some() {
                    return Err(ReplayError::FallOntoOccupied(m.to));
                }
                board.set(m.to, Some(stone));
                board.set(m.from, None);
            }
        }
        Step::Spawn { cells, colors } => {
            if cells.len() != colors.len() {
                return Err(ReplayError::SpawnLengthMismatch);
            }
            for (&cell, &color) in cells.iter().zip(colors.iter()) {
                check_bounds(cell)?;
                if board.get(cell).is_some() {
                    return Err(ReplayError::SpawnOntoOccupied(cell));
                }
                board.set(cell, Some(Stone::plain(color)));
            }
        }
        Step::Score { .. } | Step::JobComplete | Step::GameOver => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::GameState;

    #[test]
    fn game_over_json() {
        assert_eq!(serde_json::to_string(&Step::GameOver).unwrap(), r#"{"kind":"gameOver"}"#);
    }

    #[test]
    fn swap_json() {
        let s = Step::Swap {
            a: Cell::new(1, 2),
            b: Cell::new(2, 2),
        };
        assert_eq!(
            serde_json::to_string(&s).unwrap(),
            r#"{"kind":"swap","a":{"col":1,"row":2},"b":{"col":2,"row":2}}"#
        );
    }

    #[test]
    fn spawn_round_trip() {
        let s = Step::Spawn {
            cells: vec![Cell::new(0, 0), Cell::new(1, 0)],
            colors: vec![Color::Ruby, Color::Diamond],
        };
        let back: Step = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(s, back);
    }

    fn script(lead: Vec<Step>, waves: Vec<Wave>) -> MoveScript {
        MoveScript {
            lead,
            waves,
            tail: vec![],
            snapshot: GameState::with_board(0, Board::empty(), 1).snapshot(),
        }
    }

    fn grid() -> [[Color; 8]; 8] {
        let mut g = [[Color::Ruby; 8]; 8];
        for (r, row) in g.iter_mut().enumerate() {
            for (c, v) in row.iter_mut().enumerate() {
                *v = Color::ALL[(r * 3 + c) % Color::ALL.len()];
            }
        }
        g
    }

    #[test]
    fn replay_full_wave() {
        let g = grid();
        let before = Board::from_colors(g);
        let a = Cell::new(5, 7);
        let b = Cell::new(5, 6);
        let swapped = {
            let mut x = g;
            let t = x[7][5];
            x[7][5] = x[6][5];
            x[6][5] = t;
            x
        };
        let clear: Vec<Cell> = (0..3).map(|c| Cell::new(c, 7)).collect();
        let mut moves = vec![];
        for c in 0..3u8 {
            for r in (0..7u8).rev() {
                moves.push(FallMove {
                    from: Cell::new(c, r),
                    to: Cell::new(c, r + 1),
                });
            }
        }
        let spawn_cells: Vec<Cell> = (0..3).map(|c| Cell::new(c, 0)).collect();
        let sc = script(
            vec![Step::Swap { a, b }],
            vec![Wave {
                chain: 1,
                steps: vec![
                    Step::Clear {
                        cause: ClearCause::Match,
                        cells: clear,
                    },
                    Step::Fall { moves },
                    Step::Spawn {
                        cells: spawn_cells,
                        colors: vec![Color::Diamond; 3],
                    },
                ],
            }],
        );
        let mut exp = swapped;
        for c in 0..3 {
            for r in (1..8).rev() {
                exp[r][c] = swapped[r - 1][c];
            }
            exp[0][c] = Color::Diamond;
        }
        assert_eq!(replay(&before, &sc).unwrap(), Board::from_colors(exp));
    }

    #[test]
    fn replay_swap_revert_is_identity() {
        let before = Board::from_colors(grid());
        let a = Cell::new(1, 1);
        let b = Cell::new(2, 1);
        let sc = script(vec![Step::Swap { a, b }, Step::Revert { a, b }], vec![]);
        assert_eq!(replay(&before, &sc).unwrap(), before);
    }

    #[test]
    fn replay_clear_empty() {
        let sc = script(
            vec![],
            vec![Wave {
                chain: 1,
                steps: vec![Step::Clear {
                    cause: ClearCause::Match,
                    cells: vec![Cell::new(0, 0)],
                }],
            }],
        );
        assert_eq!(replay(&Board::empty(), &sc), Err(ReplayError::ClearEmpty(Cell::new(0, 0))));
    }

    #[test]
    fn replay_fall_onto_occupied() {
        let before = Board::from_colors(grid());
        let sc = script(
            vec![Step::Fall {
                moves: vec![FallMove {
                    from: Cell::new(0, 0),
                    to: Cell::new(0, 1),
                }],
            }],
            vec![],
        );
        assert_eq!(replay(&before, &sc), Err(ReplayError::FallOntoOccupied(Cell::new(0, 1))));
    }

    #[test]
    fn replay_spawn_length_mismatch() {
        let sc = script(
            vec![Step::Spawn {
                cells: vec![Cell::new(0, 0), Cell::new(1, 0)],
                colors: vec![Color::Ruby],
            }],
            vec![],
        );
        assert_eq!(replay(&Board::empty(), &sc), Err(ReplayError::SpawnLengthMismatch));
    }

    #[test]
    fn replay_out_of_bounds() {
        let sc = script(
            vec![Step::Swap {
                a: Cell::new(0, 0),
                b: Cell::new(8, 0),
            }],
            vec![],
        );
        assert_eq!(
            replay(&Board::from_colors(grid()), &sc),
            Err(ReplayError::OutOfBounds(Cell::new(8, 0)))
        );
    }

    fn json(s: &Step) -> String {
        serde_json::to_string(s).unwrap()
    }

    #[test]
    fn new_step_json() {
        let c = Cell::new(1, 2);
        assert_eq!(
            json(&Step::Clear {
                cause: ClearCause::Match,
                cells: vec![Cell::new(0, 7)]
            }),
            r#"{"kind":"clear","cause":"match","cells":[{"col":0,"row":7}]}"#
        );
        assert_eq!(json(&Step::JobComplete), r#"{"kind":"jobComplete"}"#);
        assert_eq!(
            json(&Step::Detonate { cell: c }),
            r#"{"kind":"detonate","cell":{"col":1,"row":2}}"#
        );
        assert_eq!(
            json(&Step::Unlock {
                cell: c,
                color: Color::Ruby
            }),
            r#"{"kind":"unlock","cell":{"col":1,"row":2},"color":"ruby"}"#
        );
        assert_eq!(
            json(&Step::Score {
                raw: 130,
                gain: 130,
                take: 130,
                haul: 130,
                chain: 1
            }),
            r#"{"kind":"score","raw":130,"gain":130,"take":130,"haul":130,"chain":1}"#
        );
        assert_eq!(
            json(&Step::Create {
                cell: c,
                special: Stone::plain(Color::Ruby)
            }),
            r#"{"kind":"create","cell":{"col":1,"row":2},"special":{"color":"ruby","kind":"plain"}}"#
        );
    }

    #[test]
    fn clear_cause_round_trip() {
        for cause in [ClearCause::Match, ClearCause::Blast, ClearCause::Unlock, ClearCause::Keys] {
            let back: ClearCause = serde_json::from_str(&serde_json::to_string(&cause).unwrap()).unwrap();
            assert_eq!(cause, back);
        }
    }

    #[test]
    fn replay_create() {
        let c = Cell::new(1, 2);
        let stone = Stone::plain(Color::Ruby);
        let sc = script(vec![Step::Create { cell: c, special: stone }], vec![]);
        let got = replay(&Board::empty(), &sc).unwrap();
        assert_eq!(got.get(c), Some(stone));
        let before = Board::from_colors(grid());
        assert_eq!(replay(&before, &sc), Err(ReplayError::CreateOntoOccupied(c)));
    }

    #[test]
    fn replay_markers_are_noops() {
        let before = Board::from_colors(grid());
        let c = Cell::new(1, 2);
        let sc = script(
            vec![
                Step::Detonate { cell: c },
                Step::Unlock {
                    cell: c,
                    color: Color::Ruby,
                },
                Step::Score {
                    raw: 1,
                    gain: 1,
                    take: 1,
                    haul: 1,
                    chain: 1,
                },
                Step::JobComplete,
            ],
            vec![],
        );
        assert_eq!(replay(&before, &sc).unwrap(), before);
    }
}
