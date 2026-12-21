//! Cards of the 20-card Hungarian (William Tell) pack used for Snapszer.

use serde::{Deserialize, Serialize};
use std::fmt;

/// The four Hungarian suits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Suit {
    /// Piros (hearts).
    #[serde(rename = "hearts")]
    Piros,
    /// Tök (bells).
    #[serde(rename = "bells")]
    Tok,
    /// Zöld (leaves).
    #[serde(rename = "leaves")]
    Zold,
    /// Makk (acorns).
    #[serde(rename = "acorns")]
    Makk,
}

impl Suit {
    pub const ALL: [Suit; 4] = [Suit::Piros, Suit::Tok, Suit::Zold, Suit::Makk];
}

/// Ranks in increasing trick-taking strength.
///
/// Note that in Snapszer the Tízes (ten) beats the Király (king).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Rank {
    /// Alsó (under / jack), 2 points.
    #[serde(rename = "jack")]
    Also,
    /// Felső (over / queen), 3 points.
    #[serde(rename = "queen")]
    Felso,
    /// Király (king), 4 points.
    #[serde(rename = "king")]
    Kiraly,
    /// Tízes (ten), 10 points.
    #[serde(rename = "ten")]
    Tizes,
    /// Ász (ace), 11 points.
    #[serde(rename = "ace")]
    Asz,
}

impl Rank {
    pub const ALL: [Rank; 5] = [Rank::Also, Rank::Felso, Rank::Kiraly, Rank::Tizes, Rank::Asz];

    /// Card points counted towards 66.
    pub fn points(self) -> u32 {
        match self {
            Rank::Also => 2,
            Rank::Felso => 3,
            Rank::Kiraly => 4,
            Rank::Tizes => 10,
            Rank::Asz => 11,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Card {
    pub suit: Suit,
    pub rank: Rank,
}

impl Card {
    pub const fn new(suit: Suit, rank: Rank) -> Self {
        Card { suit, rank }
    }

    pub fn points(self) -> u32 {
        self.rank.points()
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} {:?}", self.suit, self.rank)
    }
}

/// The full 20-card pack in a fixed order (suit by suit, low to high).
pub fn full_deck() -> Vec<Card> {
    Suit::ALL
        .iter()
        .flat_map(|&s| Rank::ALL.iter().map(move |&r| Card::new(s, r)))
        .collect()
}

/// A full pack shuffled deterministically from `seed`.
///
/// The engine has no dependency on a random number generator: the server
/// should pass a seed from a secure source (for example `getrandom`).
pub fn shuffled_deck(seed: u64) -> Vec<Card> {
    let mut deck = full_deck();
    shuffle(&mut deck, seed);
    deck
}

/// Fisher-Yates driven by SplitMix64.
pub(crate) fn shuffle(cards: &mut [Card], seed: u64) {
    let mut state = seed;
    for i in (1..cards.len()).rev() {
        let j = (splitmix64(&mut state) % (i as u64 + 1)) as usize;
        cards.swap(i, j);
    }
}

pub(crate) fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
