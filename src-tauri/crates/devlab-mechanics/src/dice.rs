//! The only source of randomness. A seed reproduces a run; a recorded log can be replayed.

use std::collections::VecDeque;

use devlab_contracts::DiceRoll;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};

/// Rejection sampling is written out here so a library update cannot change past results.
pub const RNG_VERSION: &str = "chacha8, rejection sampling, v1";

#[derive(Debug)]
enum Source {
    Seeded(Box<ChaCha8Rng>),
    Replay(VecDeque<DiceRoll>),
}

#[derive(Debug)]
pub struct Dice {
    source: Source,
    pub log: Vec<DiceRoll>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keep {
    All,
    High(u32),
    Low(u32),
}

impl Dice {
    pub fn seeded(seed: u64) -> Self {
        Self {
            source: Source::Seeded(Box::new(ChaCha8Rng::seed_from_u64(seed))),
            log: vec![],
        }
    }

    /// Plays back recorded dice and fails if the rules ask for different ones.
    pub fn replay(rolls: impl IntoIterator<Item = DiceRoll>) -> Self {
        Self {
            source: Source::Replay(rolls.into_iter().collect()),
            log: vec![],
        }
    }

    pub fn roll(&mut self, count: u32, sides: u32, keep: Keep) -> Result<u32, String> {
        let suffix = match keep {
            Keep::All => String::new(),
            Keep::High(n) => format!("kh{n}"),
            Keep::Low(n) => format!("kl{n}"),
        };
        let dice = format!("{count}d{sides}{suffix}");
        if !(1..=1000).contains(&count) || !(2..=1_000_000).contains(&sides) {
            return Err(format!("unreasonable dice: {dice}"));
        }
        if let Keep::High(n) | Keep::Low(n) = keep
            && !(1..=count).contains(&n)
        {
            return Err(format!("cannot keep {n} of {count} dice"));
        }
        let rolls: Vec<u32> = match &mut self.source {
            Source::Seeded(rng) => (0..count).map(|_| one(rng, sides)).collect(),
            Source::Replay(queue) => {
                let next = queue
                    .pop_front()
                    .ok_or_else(|| format!("replay ran out of dice at {dice}"))?;
                let fits = next.dice == dice
                    && next.rolls.len() == count as usize
                    && next.rolls.iter().all(|r| (1..=sides).contains(r));
                if !fits {
                    return Err(format!(
                        "replay has {} {:?} where the rules ask for {dice}",
                        next.dice, next.rolls
                    ));
                }
                next.rolls
            }
        };
        let mut sorted = rolls.clone();
        sorted.sort_unstable();
        let total = match keep {
            Keep::All => rolls.iter().sum(),
            Keep::High(n) => sorted.iter().rev().take(n as usize).sum(),
            Keep::Low(n) => sorted.iter().take(n as usize).sum(),
        };
        self.log.push(DiceRoll { dice, rolls, total });
        Ok(total)
    }
}

fn one(rng: &mut ChaCha8Rng, sides: u32) -> u32 {
    let limit = u32::MAX - u32::MAX % sides;
    loop {
        let x = rng.next_u32();
        if x < limit {
            return x % sides + 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_dice_repeat_and_cover_every_face_evenly() {
        let rolls = |seed| {
            let mut d = Dice::seeded(seed);
            (0..60_000)
                .map(|_| d.roll(1, 6, Keep::All).unwrap())
                .collect::<Vec<_>>()
        };
        let a = rolls(7);
        assert_eq!(a, rolls(7));
        assert_ne!(a, rolls(8));
        for face in 1..=6 {
            // Expected 10,000; standard deviation about 91, so 500 is over five of them.
            let n = a.iter().filter(|&&r| r == face).count();
            assert!(n.abs_diff(10_000) < 500, "face {face}: {n}");
        }
    }

    /// Pins the generator. If this fails, bump RNG_VERSION: old seeds no longer reproduce.
    #[test]
    fn generator_is_pinned() {
        let mut d = Dice::seeded(1);
        let got: Vec<u32> = (0..8).map(|_| d.roll(1, 100, Keep::All).unwrap()).collect();
        assert_eq!(got, PINNED);
    }
    const PINNED: [u32; 8] = [50, 63, 96, 1, 54, 68, 67, 1];

    #[test]
    fn keeps_and_limits() {
        let four = DiceRoll {
            dice: "4d6kh3".into(),
            rolls: vec![1, 6, 3, 5],
            total: 0,
        };
        let mut d = Dice::replay([four.clone()]);
        assert_eq!(d.roll(4, 6, Keep::High(3)), Ok(14));
        assert!(
            d.roll(4, 6, Keep::High(3)).is_err(),
            "nothing left to replay"
        );
        assert!(
            Dice::replay([four]).roll(1, 20, Keep::All).is_err(),
            "different dice"
        );
        let mut s = Dice::seeded(1);
        assert!(s.roll(0, 6, Keep::All).is_err() && s.roll(1, 1, Keep::All).is_err());
        assert!(s.roll(2, 6, Keep::Low(3)).is_err() && s.log.is_empty());
    }
}
