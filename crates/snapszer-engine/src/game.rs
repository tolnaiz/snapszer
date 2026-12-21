//! A match: several deals until one player reaches the target game points.

use crate::card::{Card, Suit, shuffled_deck};
use crate::deal::{Action, Closure, Deal, DealResult, RuleError, Seat, Trick};
use serde::{Deserialize, Serialize};

/// RULE GUESS: a match is played to 7 game points.
pub const DEFAULT_TARGET: u32 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchError {
    Rule(RuleError),
    /// The current deal is still being played.
    DealInProgress,
    MatchOver,
}

impl From<RuleError> for MatchError {
    fn from(e: RuleError) -> Self {
        MatchError::Rule(e)
    }
}

impl std::fmt::Display for MatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self, f)
    }
}

impl std::error::Error for MatchError {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Match {
    target: u32,
    scores: [u32; 2],
    deal: Deal,
    history: Vec<DealResult>,
}

impl Match {
    /// Start a match; `seed` shuffles the first deal.
    pub fn new(target: u32, first_dealer: Seat, seed: u64) -> Match {
        Match::with_deck(target, first_dealer, shuffled_deck(seed))
    }

    /// Start a match with a given first deck (useful for tests).
    pub fn with_deck(target: u32, first_dealer: Seat, deck: Vec<Card>) -> Match {
        Match {
            target,
            scores: [0, 0],
            deal: Deal::new(deck, first_dealer),
            history: Vec::new(),
        }
    }

    pub fn target(&self) -> u32 {
        self.target
    }
    pub fn score(&self, seat: Seat) -> u32 {
        self.scores[seat.index()]
    }
    pub fn deal(&self) -> &Deal {
        &self.deal
    }
    pub fn history(&self) -> &[DealResult] {
        &self.history
    }

    pub fn winner(&self) -> Option<Seat> {
        [Seat::A, Seat::B]
            .into_iter()
            .find(|s| self.scores[s.index()] >= self.target)
    }

    /// Apply an action to the current deal. When the deal ends, its game
    /// points are added to the match score.
    pub fn apply(&mut self, seat: Seat, action: Action) -> Result<Option<DealResult>, MatchError> {
        if self.winner().is_some() {
            return Err(MatchError::MatchOver);
        }
        self.deal.apply(seat, action)?;
        let result = self.deal.result();
        if let Some(r) = result {
            self.scores[r.winner.index()] += r.game_points;
            self.history.push(r);
        }
        Ok(result)
    }

    /// Start the next deal once the current one is over.
    // RULE GUESS: the deal alternates between the players.
    pub fn next_deal(&mut self, seed: u64) -> Result<(), MatchError> {
        self.next_deal_with_deck(shuffled_deck(seed))
    }

    pub fn next_deal_with_deck(&mut self, deck: Vec<Card>) -> Result<(), MatchError> {
        if self.winner().is_some() {
            return Err(MatchError::MatchOver);
        }
        if !self.deal.is_over() {
            return Err(MatchError::DealInProgress);
        }
        self.deal = Deal::new(deck, self.deal.dealer().other());
        Ok(())
    }

    /// What `seat` is allowed to see, ready to send to that player's client.
    pub fn view(&self, seat: Seat) -> PlayerView {
        let d = &self.deal;
        let mut hand = d.hand(seat).to_vec();
        hand.sort();
        PlayerView {
            seat,
            scores: self.scores,
            target: self.target,
            match_winner: self.winner(),
            dealer: d.dealer(),
            trump: d.trump(),
            trump_card: d.trump_card(),
            stock_len: d.stock_len(),
            closed: d.closed(),
            hand,
            opponent_hand_len: d.hand(seat.other()).len(),
            turn: d.turn(),
            lead: d.lead().map(|(_, c)| c),
            last_trick: d.last_trick(),
            my_tricks: d.tricks(seat),
            opponent_tricks: d.tricks(seat.other()),
            my_points: d.points(seat),
            marriages: d.marriages().to_vec(),
            pending_marriage: d.pending_marriage(),
            legal_actions: if self.winner().is_some() {
                Vec::new()
            } else {
                d.legal_actions(seat)
            },
            result: d.result(),
        }
    }
}

/// One player's view of the table. Hides the opponent's hand, the talon
/// order and (RULE GUESS / product choice) the opponent's points.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerView {
    pub seat: Seat,
    pub scores: [u32; 2],
    pub target: u32,
    pub match_winner: Option<Seat>,
    pub dealer: Seat,
    pub trump: Suit,
    pub trump_card: Option<Card>,
    pub stock_len: usize,
    pub closed: Option<Closure>,
    pub hand: Vec<Card>,
    pub opponent_hand_len: usize,
    pub turn: Seat,
    pub lead: Option<Card>,
    pub last_trick: Option<Trick>,
    pub my_tricks: u32,
    pub opponent_tricks: u32,
    pub my_points: u32,
    pub marriages: Vec<(Seat, Suit)>,
    pub pending_marriage: Option<Suit>,
    pub legal_actions: Vec<Action>,
    pub result: Option<DealResult>,
}
