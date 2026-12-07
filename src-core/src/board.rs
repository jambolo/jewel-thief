//! Board geometry and stone types.

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

pub const COLS: usize = 8;
pub const ROWS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Color {
    Ruby,
    Sapphire,
    Emerald,
    Topaz,
    Amethyst,
    Aquamarine,
    Diamond,
}

impl Color {
    pub const ALL: [Color; 7] = [
        Color::Ruby,
        Color::Sapphire,
        Color::Emerald,
        Color::Topaz,
        Color::Amethyst,
        Color::Aquamarine,
        Color::Diamond,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StoneKind {
    Plain,
    Charged,
    MasterKey,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(into = "StoneRepr", try_from = "StoneRepr")]
pub enum Stone {
    Plain(Color),
    Charged(Color),
    MasterKey,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
struct StoneRepr {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    color: Option<Color>,
    kind: StoneKind,
}

impl From<Stone> for StoneRepr {
    fn from(stone: Stone) -> StoneRepr {
        StoneRepr {
            color: stone.color(),
            kind: stone.kind(),
        }
    }
}

impl TryFrom<StoneRepr> for Stone {
    type Error = &'static str;

    fn try_from(repr: StoneRepr) -> Result<Stone, Self::Error> {
        match (repr.kind, repr.color) {
            (StoneKind::Plain, Some(c)) => Ok(Stone::Plain(c)),
            (StoneKind::Charged, Some(c)) => Ok(Stone::Charged(c)),
            (StoneKind::MasterKey, None) => Ok(Stone::MasterKey),
            (StoneKind::MasterKey, Some(_)) => Err("master key must not have a color"),
            (_, None) => Err("stone requires a color"),
        }
    }
}

impl Stone {
    pub fn plain(color: Color) -> Stone {
        Stone::Plain(color)
    }

    pub fn charged(color: Color) -> Stone {
        Stone::Charged(color)
    }

    pub fn color(&self) -> Option<Color> {
        match self {
            Stone::Plain(c) | Stone::Charged(c) => Some(*c),
            Stone::MasterKey => None,
        }
    }

    pub fn kind(&self) -> StoneKind {
        match self {
            Stone::Plain(_) => StoneKind::Plain,
            Stone::Charged(_) => StoneKind::Charged,
            Stone::MasterKey => StoneKind::MasterKey,
        }
    }

    pub fn is_charged(&self) -> bool {
        matches!(self, Stone::Charged(_))
    }

    pub fn is_master_key(&self) -> bool {
        matches!(self, Stone::MasterKey)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Cell {
    pub col: u8,
    pub row: u8,
}

impl Ord for Cell {
    fn cmp(&self, other: &Self) -> Ordering {
        self.row.cmp(&other.row).then(self.col.cmp(&other.col))
    }
}

impl PartialOrd for Cell {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Cell {
    pub fn new(col: u8, row: u8) -> Cell {
        Cell { col, row }
    }

    pub fn in_bounds(&self) -> bool {
        (self.col as usize) < COLS && (self.row as usize) < ROWS
    }

    pub fn is_adjacent(&self, other: &Cell) -> bool {
        let dc = self.col.abs_diff(other.col);
        let dr = self.row.abs_diff(other.row);
        (dc == 1 && dr == 0) || (dc == 0 && dr == 1)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Board {
    rows: [[Option<Stone>; COLS]; ROWS],
}

impl Board {
    pub fn empty() -> Board {
        Board::default()
    }

    pub fn get(&self, cell: Cell) -> Option<Stone> {
        self.rows
            .get(cell.row as usize)
            .and_then(|r| r.get(cell.col as usize))
            .copied()
            .flatten()
    }

    pub fn set(&mut self, cell: Cell, stone: Option<Stone>) {
        if let Some(slot) = self
            .rows
            .get_mut(cell.row as usize)
            .and_then(|r| r.get_mut(cell.col as usize))
        {
            *slot = stone;
        }
    }

    pub fn swap(&mut self, a: Cell, b: Cell) {
        if !a.in_bounds() || !b.in_bounds() {
            return;
        }
        let sa = self.get(a);
        let sb = self.get(b);
        self.set(a, sb);
        self.set(b, sa);
    }

    pub fn is_full(&self) -> bool {
        self.rows.iter().all(|r| r.iter().all(|s| s.is_some()))
    }

    pub fn from_colors(colors: [[Color; COLS]; ROWS]) -> Board {
        let mut board = Board::empty();
        for (r, row) in colors.iter().enumerate() {
            for (c, color) in row.iter().enumerate() {
                if let Some(slot) = board.rows.get_mut(r).and_then(|x| x.get_mut(c)) {
                    *slot = Some(Stone::plain(*color));
                }
            }
        }
        board
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_ordering_is_row_major() {
        assert!(Cell::new(7, 0) < Cell::new(0, 1));
        assert!(Cell::new(1, 2) < Cell::new(2, 2));
    }

    #[test]
    fn bounds_and_adjacency() {
        assert!(Cell::new(7, 7).in_bounds());
        assert!(!Cell::new(8, 0).in_bounds());
        assert!(Cell::new(1, 1).is_adjacent(&Cell::new(2, 1)));
        assert!(Cell::new(1, 1).is_adjacent(&Cell::new(1, 0)));
        assert!(!Cell::new(1, 1).is_adjacent(&Cell::new(1, 1)));
        assert!(!Cell::new(1, 1).is_adjacent(&Cell::new(2, 2)));
        assert!(!Cell::new(1, 1).is_adjacent(&Cell::new(3, 1)));
    }

    #[test]
    fn out_of_bounds_is_safe() {
        let mut b = Board::empty();
        assert_eq!(b.get(Cell::new(8, 0)), None);
        assert_eq!(b.get(Cell::new(0, 255)), None);
        b.set(Cell::new(8, 0), Some(Stone::plain(Color::Ruby)));
        b.set(Cell::new(0, 255), Some(Stone::plain(Color::Ruby)));
        b.set(Cell::new(0, 0), Some(Stone::plain(Color::Ruby)));
        b.swap(Cell::new(0, 0), Cell::new(8, 0));
        assert_eq!(b.get(Cell::new(0, 0)), Some(Stone::plain(Color::Ruby)));
        b.swap(Cell::new(0, 0), Cell::new(1, 0));
        assert_eq!(b.get(Cell::new(0, 0)), None);
        assert_eq!(b.get(Cell::new(1, 0)), Some(Stone::plain(Color::Ruby)));
    }

    #[test]
    fn from_colors_is_full() {
        assert!(!Board::empty().is_full());
        let b = Board::from_colors([[Color::Topaz; COLS]; ROWS]);
        assert!(b.is_full());
        assert_eq!(b.get(Cell::new(3, 4)), Some(Stone::plain(Color::Topaz)));
    }

    #[test]
    fn serde_json_shapes() {
        assert_eq!(serde_json::to_string(&Cell::new(1, 2)).unwrap(), r#"{"col":1,"row":2}"#);
        assert_eq!(
            serde_json::to_string(&Stone::plain(Color::Ruby)).unwrap(),
            r#"{"color":"ruby","kind":"plain"}"#
        );
        let stones = [
            (Stone::plain(Color::Ruby), r#"{"color":"ruby","kind":"plain"}"#),
            (Stone::charged(Color::Ruby), r#"{"color":"ruby","kind":"charged"}"#),
            (Stone::MasterKey, r#"{"kind":"masterKey"}"#),
        ];
        for (stone, expected) in stones {
            let json = serde_json::to_string(&stone).unwrap();
            assert_eq!(json, expected);
            assert_eq!(serde_json::from_str::<Stone>(&json).unwrap(), stone);
        }
        assert!(serde_json::from_str::<Stone>(r#"{"kind":"plain"}"#).is_err());
        assert!(serde_json::from_str::<Stone>(r#"{"color":"ruby","kind":"masterKey"}"#).is_err());
        let mut b = Board::from_colors([[Color::Emerald; COLS]; ROWS]);
        b.set(Cell::new(2, 2), None);
        let json = serde_json::to_string(&b).unwrap();
        let back: Board = serde_json::from_str(&json).unwrap();
        assert_eq!(b, back);
    }
}
