//! The seed shown on the score card's Seed row and on the pause screen's desktop, and the ways to
//! change it: a step, digits typed on the keyboard, and its digits one by one, for the pad (user,
//! 2026-12-29: "pressing A can let you type a seed").

use bevy::prelude::Resource;

/// The most digits a seed has (a `u64`).
const LONGEST: usize = 20;

/// Starts at the run's seed whenever a menu opens; steps change it, typed digits replace it
/// (Backspace deletes).
#[derive(Resource, Debug, Default)]
pub struct SeedEntry {
    pub value: u64,
    pub typed: String,
    digits: Option<Digits>,
}

/// The seed's digits opened on the score card, and which one is picked. Past the last there is an
/// empty place, where another begins.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Digits {
    text: String,
    at: usize,
}

impl SeedEntry {
    pub fn reset_to(&mut self, seed: u64) {
        *self = Self {
            value: seed,
            ..Self::default()
        };
    }

    /// A typed digit replaces the stepped value (at most 20 digits, a `u64`).
    pub fn push_digit(&mut self, d: char) {
        self.close_digits();
        if self.typed.len() >= LONGEST {
            return;
        }
        self.typed.push(d);
        if let Ok(v) = self.typed.parse() {
            self.value = v;
        } else {
            self.typed.pop();
        }
    }

    pub fn backspace(&mut self) {
        self.close_digits();
        self.typed.pop();
        self.value = self.typed.parse().unwrap_or(0);
    }

    pub fn step(&mut self, by: i64) {
        self.close_digits();
        self.typed.clear();
        self.value = self.value.saturating_add_signed(by);
    }

    /// Open the digits, the last one picked.
    pub fn open_digits(&mut self) {
        let text = self.value.to_string();
        self.digits = Some(Digits {
            at: text.len() - 1,
            text,
        });
    }

    /// The seed stays as the digits left it; the next one typed on the keyboard begins a new one.
    pub fn close_digits(&mut self) {
        if self.digits.take().is_some() {
            self.typed.clear();
        }
    }

    pub fn digits_open(&self) -> bool {
        self.digits.is_some()
    }

    /// The open digits as they are drawn: before the picked one, the picked one, after it.
    pub fn digits_shown(&self) -> Option<[String; 3]> {
        let Digits { text, at } = self.digits.as_ref()?;
        let mut shown = text.clone();
        if text.len() < LONGEST {
            shown.push('_');
        }
        Some([
            shown[..*at].to_string(),
            shown[*at..=*at].to_string(),
            shown[at + 1..].to_string(),
        ])
    }

    /// Pick the next digit (1) or the one before (-1), round at the ends.
    pub fn pick_digit(&mut self, by: i32) {
        if let Some(Digits { text, at }) = &mut self.digits {
            let places = text.len() + usize::from(text.len() < LONGEST);
            *at = (*at as i32 + by).rem_euclid(places as i32) as usize;
        }
    }

    /// The picked digit up (1) or down (-1), round at 9 and 0; the empty place begins at 0 or 9. A
    /// digit that would make a seed larger than there is one is passed over.
    pub fn change_digit(&mut self, by: i32) {
        let Some(Digits { text, at }) = &mut self.digits else {
            return;
        };
        let now = text[*at..].chars().next().and_then(|c| c.to_digit(10));
        // (From the empty place the first step up comes to 0, the first down to 9.)
        let from = now.map_or(if by > 0 { -1 } else { 10 }, |d| d as i32);
        for n in 1..=10 {
            let digit = (from + by * n).rem_euclid(10).to_string();
            let mut to = text.clone();
            to.replace_range(*at..(*at + 1).min(text.len()), &digit);
            if let Ok(v) = to.parse() {
                self.value = v;
                *text = to;
                return;
            }
        }
    }

    /// Take the picked digit away; at the empty place, the one before it.
    pub fn erase_digit(&mut self) {
        let Some(Digits { text, at }) = &mut self.digits else {
            return;
        };
        if *at < text.len() {
            text.remove(*at);
            *at = (*at).min(text.len().saturating_sub(1));
        } else {
            text.pop();
            *at = text.len();
        }
        self.value = text.parse().unwrap_or(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(seed: u64) -> SeedEntry {
        let mut e = SeedEntry::default();
        e.reset_to(seed);
        e.open_digits();
        e
    }

    fn shown(e: &SeedEntry) -> String {
        let [before, at, after] = e.digits_shown().expect("open digits");
        format!("{before}[{at}]{after}")
    }

    #[test]
    fn seed_entry_types_steps_and_deletes() {
        let mut e = SeedEntry::default();
        e.reset_to(42);
        e.step(1);
        assert_eq!(e.value, 43);
        e.push_digit('7');
        assert_eq!(
            e.value, 7,
            "the first typed digit replaces the stepped value"
        );
        e.push_digit('0');
        assert_eq!(e.value, 70);
        e.backspace();
        assert_eq!(e.value, 7);
        e.backspace();
        assert_eq!(e.value, 0);
        e.step(-1);
        assert_eq!(e.value, 0, "saturates at zero");
        for _ in 0..25 {
            e.push_digit('9');
        }
        assert_eq!(e.typed.len(), 19, "stops at what fits a u64");
    }

    #[test]
    fn the_digits_are_picked_and_changed_one_by_one() {
        let mut e = open(429);
        assert_eq!(shown(&e), "42[9]_");
        e.change_digit(1);
        assert_eq!((shown(&e).as_str(), e.value), ("42[0]_", 420));
        e.change_digit(-1);
        e.pick_digit(-1);
        e.change_digit(1);
        assert_eq!((shown(&e).as_str(), e.value), ("4[3]9_", 439));
        e.pick_digit(-1);
        e.pick_digit(-1);
        assert_eq!(shown(&e), "439[_]", "round at the end");
        e.change_digit(1);
        assert_eq!((shown(&e).as_str(), e.value), ("439[0]_", 4390));
        e.pick_digit(1);
        e.change_digit(-1);
        assert_eq!((shown(&e).as_str(), e.value), ("4390[9]_", 43909));
        e.close_digits();
        assert_eq!(e.value, 43909, "what was picked stays");
        e.push_digit('1');
        assert_eq!(e.value, 1, "typed after it, a new one begins");
    }

    #[test]
    fn digits_are_taken_away_down_to_none_and_begun_again() {
        let mut e = open(4281);
        e.pick_digit(-1);
        e.erase_digit();
        assert_eq!((shown(&e).as_str(), e.value), ("42[1]_", 421));
        e.erase_digit();
        assert_eq!((shown(&e).as_str(), e.value), ("4[2]_", 42));
        e.pick_digit(1);
        e.erase_digit();
        assert_eq!((shown(&e).as_str(), e.value), ("4[_]", 4));
        (0..3).for_each(|_| e.erase_digit());
        assert_eq!((shown(&e).as_str(), e.value), ("[_]", 0));
        (0..2).for_each(|_| e.change_digit(1));
        assert_eq!((shown(&e).as_str(), e.value), ("[1]_", 1));
    }

    #[test]
    fn no_digit_makes_a_seed_larger_than_the_largest() {
        let mut e = open(u64::MAX);
        assert_eq!(shown(&e), "1844674407370955161[5]", "no place for more");
        e.change_digit(1);
        assert_eq!(e.value, u64::MAX - 5, "6 to 9 are passed over");
        e.pick_digit(1);
        e.change_digit(1);
        assert_eq!(e.value, 8_446_744_073_709_551_610, "0 at the front");
        // 19 nines: nothing can stand after them, and nothing breaks.
        let mut e = open(9_999_999_999_999_999_999);
        e.pick_digit(1);
        e.change_digit(1);
        assert_eq!(e.value, 9_999_999_999_999_999_999);
    }
}
