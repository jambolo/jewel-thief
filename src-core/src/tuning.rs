//! Tuning: every rule number, with the scoring, multiplier and target formulas.

/// All tunable rule numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tuning {
    /// Match group base, times chain.
    pub match_points: u64,
    /// Flat bonus: a run of exactly 4.
    pub len4: u64,
    /// Flat bonus: a run of 5 or more.
    pub len5: u64,
    /// Flat bonus: a group of 2 or more runs (L/T/+).
    pub cross: u64,
    /// Any master-key activation.
    pub key_use: u64,
    /// Per plain stone cleared by an unlock.
    pub key_plain: u64,
    /// Per charged stone cleared by an unlock.
    pub key_charged: u64,
    /// Per plain stone destroyed by a blast.
    pub blast_plain: u64,
    /// Per charged stone destroyed by a blast.
    pub blast_charged: u64,
    /// Per master key destroyed by a blast.
    pub keylost: u64,
    /// Tip-off base cost (used in a later phase).
    pub tip: u64,
    /// Haul target = (target_base + target_step*n) * (target_scale_base + target_scale_step*n), n = job-1.
    pub target_base: u64,
    pub target_step: u64,
    pub target_scale_base: u64,
    pub target_scale_step: u64,
    /// Multiplier x2 = mult_base_x2 + mult_step_x2*(job-1).
    pub mult_base_x2: u64,
    pub mult_step_x2: u64,
}

impl Default for Tuning {
    fn default() -> Self {
        Tuning {
            match_points: 10,
            len4: 10,
            len5: 20,
            cross: 10,
            key_use: 75,
            key_plain: 20,
            key_charged: 60,
            blast_plain: 20,
            blast_charged: 60,
            keylost: 0,
            tip: 50,
            target_base: 50,
            target_step: 15,
            target_scale_base: 10,
            target_scale_step: 5,
            mult_base_x2: 2,
            mult_step_x2: 1,
        }
    }
}

impl Tuning {
    /// Score multiplier doubled (so it stays an integer); job 0 counts as job 1.
    pub fn multiplier_x2(&self, job: u32) -> u64 {
        let n = u64::from(job.saturating_sub(1));
        self.mult_base_x2.saturating_add(self.mult_step_x2.saturating_mul(n))
    }

    /// Haul target for a job; job 0 counts as job 1.
    pub fn haul_target(&self, job: u32) -> u64 {
        let n = u64::from(job.saturating_sub(1));
        let a = self.target_base.saturating_add(self.target_step.saturating_mul(n));
        let b = self
            .target_scale_base
            .saturating_add(self.target_scale_step.saturating_mul(n));
        a.saturating_mul(b)
    }

    /// Multiplied gain for a raw score: raw * multiplier / 2, floored.
    pub fn gain(&self, raw: u64, job: u32) -> u64 {
        raw.saturating_mul(self.multiplier_x2(job)) / 2
    }

    /// Raw score of a match group: base times chain plus one flat shape bonus.
    pub fn group_score(&self, chain: u32, longest_run: usize, run_count: usize) -> u64 {
        let bonus = if longest_run >= 5 {
            self.len5
        } else if longest_run == 4 {
            self.len4
        } else if run_count >= 2 {
            self.cross
        } else {
            0
        };
        self.match_points.saturating_mul(u64::from(chain)).saturating_add(bonus)
    }

    /// Raw score of a master-key unlock clearing the given stones.
    pub fn unlock_score(&self, plain: u64, charged: u64) -> u64 {
        self.key_use
            .saturating_add(self.key_plain.saturating_mul(plain))
            .saturating_add(self.key_charged.saturating_mul(charged))
    }

    /// Raw score of a master-key activation by itself.
    pub fn keys_score(&self) -> u64 {
        self.key_use
    }

    /// Raw score of a blast destroying the given stones and keys.
    pub fn blast_score(&self, plain: u64, charged: u64, keys: u64) -> u64 {
        self.blast_plain
            .saturating_mul(plain)
            .saturating_add(self.blast_charged.saturating_mul(charged))
            .saturating_add(self.keylost.saturating_mul(keys))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_rules() {
        let t = Tuning::default();
        let got = [
            t.match_points,
            t.len4,
            t.len5,
            t.cross,
            t.key_use,
            t.key_plain,
            t.key_charged,
            t.blast_plain,
            t.blast_charged,
            t.keylost,
            t.tip,
            t.target_base,
            t.target_step,
            t.target_scale_base,
            t.target_scale_step,
            t.mult_base_x2,
            t.mult_step_x2,
        ];
        assert_eq!(got, [10, 10, 20, 10, 75, 20, 60, 20, 60, 0, 50, 50, 15, 10, 5, 2, 1]);
    }

    #[test]
    fn rule_r15_multiplier_by_job() {
        let t = Tuning::default();
        let got: Vec<u64> = (1..=4).map(|j| t.multiplier_x2(j)).collect();
        assert_eq!(got, vec![2, 3, 4, 5]);
        assert_eq!(t.multiplier_x2(0), 2);
    }

    #[test]
    fn rule_r15_gain_is_floored() {
        let t = Tuning::default();
        assert_eq!(t.gain(10, 1), 10);
        assert_eq!(t.gain(195, 2), 292);
        assert_eq!(t.gain(1, 2), 1);
        let _ = t.gain(u64::MAX, 4);
    }

    #[test]
    fn rule_r16_haul_target_jobs_1_to_4() {
        let t = Tuning::default();
        let got: Vec<u64> = (1..=4).map(|j| t.haul_target(j)).collect();
        assert_eq!(got, vec![500, 975, 1600, 2375]);
        assert_eq!(t.haul_target(0), 500);
        let _ = t.haul_target(u32::MAX);
    }

    #[test]
    fn group_score_cases() {
        let t = Tuning::default();
        assert_eq!(t.group_score(1, 3, 1), 10);
        assert_eq!(t.group_score(1, 4, 1), 20);
        assert_eq!(t.group_score(1, 5, 1), 30);
        assert_eq!(t.group_score(2, 3, 2), 30);
        assert_eq!(t.group_score(1, 5, 2), 30);
        assert_eq!(t.group_score(3, 3, 1), 30);
    }

    #[test]
    fn unlock_keys_blast_scores() {
        let t = Tuning::default();
        assert_eq!(t.unlock_score(6, 0), 195);
        assert_eq!(t.unlock_score(9, 1), 315);
        assert_eq!(t.keys_score(), 75);
        assert_eq!(t.blast_score(6, 0, 0), 120);
        assert_eq!(t.blast_score(8, 1, 1), 220);
    }
}
