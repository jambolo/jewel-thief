//! Deterministic seeded random number generator.

use crate::board::Color;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{RngCore, SeedableRng};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GameRng(ChaCha8Rng);

impl GameRng {
    pub fn from_seed(seed: u64) -> GameRng {
        GameRng(ChaCha8Rng::seed_from_u64(seed))
    }

    pub fn next_color(&mut self) -> Color {
        Color::ALL[(self.0.next_u32() % 7) as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seq(rng: &mut GameRng, n: usize) -> Vec<Color> {
        (0..n).map(|_| rng.next_color()).collect()
    }

    #[test]
    fn same_seed_same_sequence() {
        let a = seq(&mut GameRng::from_seed(42), 50);
        let b = seq(&mut GameRng::from_seed(42), 50);
        assert_eq!(a, b);
    }

    #[test]
    fn different_seeds_differ() {
        let a = seq(&mut GameRng::from_seed(1), 50);
        let b = seq(&mut GameRng::from_seed(2), 50);
        assert_ne!(a, b);
    }

    #[test]
    fn serde_round_trip_continues() {
        let mut rng = GameRng::from_seed(7);
        let _ = seq(&mut rng, 13);
        let json = serde_json::to_string(&rng).unwrap();
        let mut back: GameRng = serde_json::from_str(&json).unwrap();
        assert_eq!(rng, back);
        assert_eq!(seq(&mut rng, 20), seq(&mut back, 20));
    }
}
