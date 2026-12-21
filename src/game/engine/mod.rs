//! The interface between the room/lobby layer and the Snapszer rules.
//!
//! The room layer only talks to a game through the [`Game`] trait, which
//! [`rules::RulesMatch`] implements with the `snapszer-engine` crate.

use serde::{Deserialize, Serialize};

pub mod rules;

/// Seat index in a room: 0 or 1.
pub type Seat = usize;

/// Hungarian suits: piros (hearts), tök (bells), zöld (leaves), makk (acorns).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Suit {
    Hearts,
    Bells,
    Leaves,
    Acorns,
}

impl Suit {
    pub const ALL: [Suit; 4] = [Suit::Hearts, Suit::Bells, Suit::Leaves, Suit::Acorns];
}

/// alsó (jack), felső (queen), király (king), tízes, ász.
/// Declared in ascending trick-taking strength, so `Ord` compares strength.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Rank {
    Jack,
    Queen,
    King,
    Ten,
    Ace,
}

impl Rank {
    pub const ALL: [Rank; 5] = [Rank::Jack, Rank::Queen, Rank::King, Rank::Ten, Rank::Ace];

    pub fn points(self) -> u32 {
        match self {
            Rank::Jack => 2,
            Rank::Queen => 3,
            Rank::King => 4,
            Rank::Ten => 10,
            Rank::Ace => 11,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Card {
    pub suit: Suit,
    pub rank: Rank,
}

/// Everything a player can do to a running match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Play a card (lead or follow).
    Play(Card),
    /// Announce a marriage (20, or 40 in trumps) and lead `card`,
    /// which must be the king or queen of that marriage.
    Announce(Card),
    /// Close the talon (only when on lead).
    CloseTalon,
    /// Swap the trump jack in hand for the face-up trump card.
    ExchangeTrumpJack,
    /// Claim to have reached 66 card points (only when on lead). A wrong
    /// claim loses the deal.
    Declare66,
    /// Start the next deal once a deal is over (or a new match once the match is over).
    NextDeal,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Phase {
    Playing,
    DealOver(DealResult),
    MatchOver(DealResult),
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct DealResult {
    pub winner: Seat,
    /// Game points the winner got for this deal (1, 2 or 3).
    pub game_points: u32,
    /// Card points of both players at the end of the deal, revealed to both.
    pub points: [u32; 2],
    pub reason: String,
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayedCard {
    pub seat: Seat,
    pub card: Card,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Marriage {
    pub seat: Seat,
    pub suit: Suit,
    pub points: u32,
}

/// What one player is allowed to see. Never contains the opponent's hand
/// or the order of the talon.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct PlayerView {
    pub seat: Seat,
    pub hand: Vec<Card>,
    pub opponent_hand_count: usize,
    pub trump_suit: Suit,
    /// Face-up trump card under the talon, while it is still there.
    pub trump_card: Option<Card>,
    /// Cards left in the talon, including the face-up trump card.
    pub talon_count: usize,
    pub closed_by: Option<Seat>,
    /// Cards on the table in the current trick, in play order.
    pub trick: Vec<PlayedCard>,
    pub last_trick: Option<Vec<PlayedCard>>,
    /// Whose move it is; `None` when the deal is over.
    pub turn: Option<Seat>,
    pub dealer: Seat,
    pub my_points: u32,
    pub my_tricks: usize,
    pub opponent_tricks: usize,
    pub marriages: Vec<Marriage>,
    /// Game points in the match so far, indexed by seat.
    pub match_score: [u32; 2],
    pub match_target: u32,
    pub phase: Phase,
    /// Hints for the UI; the engine still validates every action.
    pub legal_cards: Vec<Card>,
    pub can_close: bool,
    pub can_exchange: bool,
    pub can_announce: Vec<Suit>,
    pub can_declare_66: bool,
}

/// A running match between seat 0 and seat 1.
pub trait Game: Send {
    /// The state as seen by `seat`.
    fn view(&self, seat: Seat) -> PlayerView;
    /// Apply an action for `seat`, or explain why it is not allowed.
    fn apply(&mut self, seat: Seat, action: Action) -> Result<(), String>;
    /// Let the computer make one move for `seat`, using only what `seat` may see.
    fn play_for_computer(&mut self, seat: Seat) -> Result<(), String>;
}

pub fn new_match() -> Box<dyn Game> {
    Box::new(rules::RulesMatch::new(rand::random_range(0..2), rand::random()))
}
