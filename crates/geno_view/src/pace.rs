//! How fast the window runs the simulation: several steps per picture, one step every few
//! pictures to watch a division slowly, or paused and advanced one step at a time.

/// Fastest pace: 2^8 = 256 steps per picture.
const FASTEST: i32 = 8;
/// Slowest pace: one step every 2^6 = 64 pictures, about one a second.
const SLOWEST: i32 = -6;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pace {
    /// Power of two of the pace: 3 is 8 steps per picture, -2 is one step every 4 pictures.
    level: i32,
    paused: bool,
    /// Pictures drawn since the last step, when slower than one step per picture.
    waited: u32,
    /// Steps asked one at a time while paused, not yet run.
    asked: u32,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            level: 3,
            paused: false,
            waited: 0,
            asked: 0,
        }
    }
}

impl Pace {
    pub fn faster(&mut self) {
        self.level = (self.level + 1).min(FASTEST);
        self.waited = 0;
    }

    pub fn slower(&mut self) {
        self.level = (self.level - 1).max(SLOWEST);
        self.waited = 0;
    }

    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
        self.asked = 0;
        self.waited = 0;
    }

    /// Pauses if needed and asks for exactly one more step.
    pub fn step_once(&mut self) {
        self.paused = true;
        self.asked += 1;
    }

    pub fn paused(&self) -> bool {
        self.paused
    }

    /// Steps to run before drawing the next picture.
    pub fn steps_for_picture(&mut self) -> u32 {
        if self.paused {
            return std::mem::take(&mut self.asked);
        }
        if self.level >= 0 {
            return 1 << self.level;
        }
        self.waited += 1;
        if self.waited >= 1 << -self.level {
            self.waited = 0;
            1
        } else {
            0
        }
    }

    /// The pace in words, for the window title.
    pub fn label(&self) -> String {
        if self.paused {
            "en pause (flèche droite : un pas)".to_string()
        } else if self.level >= 0 {
            format!("{} pas par image", 1u32 << self.level)
        } else {
            format!("1 pas toutes les {} images", 1u32 << -self.level)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(pace: &mut Pace, pictures: u32) -> u32 {
        (0..pictures).map(|_| pace.steps_for_picture()).sum()
    }

    #[test]
    fn starts_at_eight_steps_per_picture() {
        let mut pace = Pace::default();
        assert_eq!(run(&mut pace, 10), 80);
        assert_eq!(pace.label(), "8 pas par image");
    }

    #[test]
    fn below_one_step_per_picture_steps_are_spread_out() {
        let mut pace = Pace::default();
        for _ in 0..5 {
            pace.slower();
        }
        assert_eq!(pace.label(), "1 pas toutes les 4 images");
        assert_eq!(run(&mut pace, 40), 10);
        let spread: Vec<u32> = (0..8).map(|_| pace.steps_for_picture()).collect();
        assert_eq!(spread, [0, 0, 0, 1, 0, 0, 0, 1]);
    }

    #[test]
    fn pace_is_bounded_both_ways() {
        let mut pace = Pace::default();
        for _ in 0..30 {
            pace.slower();
        }
        assert_eq!(pace.label(), "1 pas toutes les 64 images");
        assert_eq!(run(&mut pace, 640), 10);
        for _ in 0..30 {
            pace.faster();
        }
        assert_eq!(run(&mut pace, 2), 512);
    }

    #[test]
    fn paused_runs_only_the_steps_asked_one_at_a_time() {
        let mut pace = Pace::default();
        pace.toggle_pause();
        assert_eq!(run(&mut pace, 10), 0);
        pace.step_once();
        pace.step_once();
        assert_eq!(pace.steps_for_picture(), 2);
        assert_eq!(run(&mut pace, 10), 0);
        pace.toggle_pause();
        assert_eq!(run(&mut pace, 1), 8);
    }

    #[test]
    fn a_single_step_while_running_pauses_after_it() {
        let mut pace = Pace::default();
        pace.step_once();
        assert!(pace.paused());
        assert_eq!(run(&mut pace, 5), 1);
    }
}
