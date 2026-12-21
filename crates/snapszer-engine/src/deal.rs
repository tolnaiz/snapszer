//! One deal (hand) of Snapszer: from dealing the cards until someone wins
//! game points.

use crate::card::{Card, Rank, Suit, shuffle};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Card points needed to win a deal.
pub const WINNING_POINTS: u32 = 66;
/// Below this many card points the loser is "schneider" and the winner scores 2.
pub const SCHNEIDER_POINTS: u32 = 33;
/// Cards in each hand after dealing.
pub const HAND_SIZE: usize = 5;

/// One of the two players.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Seat {
    A,
    B,
}

impl Seat {
    pub fn other(self) -> Seat {
        match self {
            Seat::A => Seat::B,
            Seat::B => Seat::A,
        }
    }

    pub fn index(self) -> usize {
        match self {
            Seat::A => 0,
            Seat::B => 1,
        }
    }
}

/// Everything a player can do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum Action {
    /// Lead or answer with a card.
    Play(Card),
    /// Announce a marriage (Király + Felső of one suit): 20, or 40 in trumps.
    /// Only the player on lead may announce, and must then lead one of the
    /// two cards (or declare 66 straight away).
    Marriage(Suit),
    /// Swap the trump Alsó in hand for the face-up trump card.
    ExchangeTrump,
    /// Close (cover) the talon: no more drawing, strict rules apply.
    CloseTalon,
    /// Claim to have reached 66 points, ending the deal.
    Declare66,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleError {
    DealOver,
    NotYourTurn,
    /// The action is only allowed for the player on lead, before leading.
    NotOnLead,
    CardNotInHand,
    /// After the talon is closed or exhausted: must follow suit, must beat
    /// if possible, must trump if void.
    IllegalCard,
    NoSuchMarriage,
    /// After announcing a marriage the Király or Felső of that suit must be led.
    MustLeadMarriageCard,
    CannotExchangeTrump,
    CannotCloseTalon,
}

impl fmt::Display for RuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

impl std::error::Error for RuleError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trick {
    pub leader: Seat,
    pub led: Card,
    pub reply: Card,
    pub winner: Seat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Closure {
    pub by: Seat,
    /// Tricks the closer's opponent had taken when the talon was closed.
    pub opponent_tricks_at_close: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EndReason {
    /// A player correctly claimed 66 (or reached 66 on the last trick).
    Reached66 { by: Seat },
    /// A player claimed 66 without having it.
    FalseClaim { by: Seat },
    /// The player who closed the talon did not reach 66.
    CloserFailed { by: Seat },
    /// Talon ran out, nobody reached 66: the last trick wins the deal.
    LastTrick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DealResult {
    pub winner: Seat,
    /// Game points (1-3) awarded to the winner.
    pub game_points: u32,
    pub reason: EndReason,
    /// Final counted points (cards + marriages that count), indexed by seat.
    pub points: [u32; 2],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deal {
    dealer: Seat,
    trump: Suit,
    hands: [Vec<Card>; 2],
    /// Face-down talon; index 0 is drawn next.
    stock: Vec<Card>,
    /// The face-up trump card under the talon, until someone draws it.
    trump_card: Option<Card>,
    /// Who swapped the trump Alsó, and the card they took for it.
    exchanged: Option<(Seat, Card)>,
    turn: Seat,
    /// The card led to the current trick, waiting for an answer.
    lead: Option<(Seat, Card)>,
    won: [Vec<Card>; 2],
    tricks: [u32; 2],
    marriage_points: [u32; 2],
    marriages: Vec<(Seat, Suit)>,
    pending_marriage: Option<Suit>,
    closed: Option<Closure>,
    last_trick: Option<Trick>,
    result: Option<DealResult>,
}

impl Deal {
    /// Deal from a 20-card `deck` (top of the deck first).
    ///
    /// Dealing order: 3 cards to the non-dealer, 3 to the dealer, one card
    /// face up for trump, then 2 and 2. The other 9 cards form the talon.
    /// The non-dealer leads the first trick.
    ///
    /// Panics if `deck` is not a full 20-card Snapszer pack.
    pub fn new(deck: Vec<Card>, dealer: Seat) -> Deal {
        let mut sorted = deck.clone();
        sorted.sort();
        let mut full = crate::card::full_deck();
        full.sort();
        assert_eq!(sorted, full, "a deal needs the full 20-card pack");

        let forehand = dealer.other();
        let mut cards = deck.into_iter();
        let mut hands: [Vec<Card>; 2] = [Vec::new(), Vec::new()];
        let mut give = |seat: Seat, n: usize, cards: &mut std::vec::IntoIter<Card>| {
            for _ in 0..n {
                hands[seat.index()].push(cards.next().unwrap());
            }
        };
        give(forehand, 3, &mut cards);
        give(dealer, 3, &mut cards);
        let trump_card = cards.next().unwrap();
        give(forehand, 2, &mut cards);
        give(dealer, 2, &mut cards);
        let stock: Vec<Card> = cards.collect();

        Deal {
            dealer,
            trump: trump_card.suit,
            hands,
            stock,
            trump_card: Some(trump_card),
            exchanged: None,
            turn: forehand,
            lead: None,
            won: [Vec::new(), Vec::new()],
            tricks: [0, 0],
            marriage_points: [0, 0],
            marriages: Vec::new(),
            pending_marriage: None,
            closed: None,
            last_trick: None,
            result: None,
        }
    }

    // ---- queries -------------------------------------------------------

    pub fn dealer(&self) -> Seat {
        self.dealer
    }
    pub fn trump(&self) -> Suit {
        self.trump
    }
    pub fn trump_card(&self) -> Option<Card> {
        self.trump_card
    }
    pub fn hand(&self, seat: Seat) -> &[Card] {
        &self.hands[seat.index()]
    }
    /// Face-down cards left in the talon (not counting the trump card).
    pub fn stock_len(&self) -> usize {
        self.stock.len()
    }
    pub fn turn(&self) -> Seat {
        self.turn
    }
    pub fn lead(&self) -> Option<(Seat, Card)> {
        self.lead
    }
    pub fn last_trick(&self) -> Option<Trick> {
        self.last_trick
    }
    pub fn tricks(&self, seat: Seat) -> u32 {
        self.tricks[seat.index()]
    }
    pub fn won_cards(&self, seat: Seat) -> &[Card] {
        &self.won[seat.index()]
    }
    pub fn marriages(&self) -> &[(Seat, Suit)] {
        &self.marriages
    }
    pub fn pending_marriage(&self) -> Option<Suit> {
        self.pending_marriage
    }
    pub fn closed(&self) -> Option<Closure> {
        self.closed
    }
    pub fn result(&self) -> Option<DealResult> {
        self.result
    }
    pub fn is_over(&self) -> bool {
        self.result.is_some()
    }

    /// True once the talon is closed or used up: strict play rules apply
    /// and nobody draws.
    pub fn strict(&self) -> bool {
        self.closed.is_some() || (self.stock.is_empty() && self.trump_card.is_none())
    }

    /// Points that count towards 66: card points of won tricks, plus marriage
    /// points once the player has taken at least one trick.
    pub fn points(&self, seat: Seat) -> u32 {
        let i = seat.index();
        let cards: u32 = self.won[i].iter().map(|c| c.points()).sum();
        let marriages = if self.tricks[i] > 0 { self.marriage_points[i] } else { 0 };
        cards + marriages
    }

    /// Marriage points announced by `seat` (counted or not yet).
    pub fn announced_marriage_points(&self, seat: Seat) -> u32 {
        self.marriage_points[seat.index()]
    }

    fn on_lead(&self, seat: Seat) -> bool {
        self.result.is_none() && self.turn == seat && self.lead.is_none()
    }

    /// The cards `seat` may play right now.
    pub fn playable_cards(&self, seat: Seat) -> Vec<Card> {
        if self.result.is_some() || self.turn != seat {
            return Vec::new();
        }
        let hand = &self.hands[seat.index()];
        match self.lead {
            None => match self.pending_marriage {
                Some(s) => hand
                    .iter()
                    .copied()
                    .filter(|c| c.suit == s && matches!(c.rank, Rank::Kiraly | Rank::Felso))
                    .collect(),
                None => hand.clone(),
            },
            Some((_, led)) => self.legal_replies(hand, led),
        }
    }

    fn legal_replies(&self, hand: &[Card], led: Card) -> Vec<Card> {
        if !self.strict() {
            return hand.to_vec();
        }
        let same: Vec<Card> = hand.iter().copied().filter(|c| c.suit == led.suit).collect();
        if !same.is_empty() {
            let higher: Vec<Card> = same.iter().copied().filter(|c| c.rank > led.rank).collect();
            return if higher.is_empty() { same } else { higher };
        }
        let trumps: Vec<Card> = hand.iter().copied().filter(|c| c.suit == self.trump).collect();
        if !trumps.is_empty() {
            return trumps;
        }
        hand.to_vec()
    }

    fn marriage_available(&self, seat: Seat, suit: Suit) -> bool {
        let hand = &self.hands[seat.index()];
        hand.contains(&Card::new(suit, Rank::Kiraly))
            && hand.contains(&Card::new(suit, Rank::Felso))
            && !self.marriages.iter().any(|&(_, s)| s == suit)
    }

    fn can_exchange_trump(&self, seat: Seat) -> bool {
        // RULE GUESS: allowed only for the player on lead, before leading,
        // while the talon is open and at least one face-down card is left
        // under the trump card. No trick needs to have been won first.
        self.on_lead(seat)
            && self.pending_marriage.is_none()
            && self.closed.is_none()
            && self.trump_card.is_some()
            && !self.stock.is_empty()
            && self.hands[seat.index()].contains(&Card::new(self.trump, Rank::Also))
    }

    fn can_close(&self, seat: Seat) -> bool {
        // RULE GUESS: the player on lead may close before leading, including
        // before the very first trick, as long as the trump card is still
        // under the talon.
        self.on_lead(seat) && self.pending_marriage.is_none() && self.closed.is_none() && self.trump_card.is_some()
    }

    /// Every action `seat` may take right now.
    pub fn legal_actions(&self, seat: Seat) -> Vec<Action> {
        let mut actions: Vec<Action> = self.playable_cards(seat).into_iter().map(Action::Play).collect();
        if self.on_lead(seat) {
            if self.pending_marriage.is_none() {
                for suit in Suit::ALL {
                    if self.marriage_available(seat, suit) {
                        actions.push(Action::Marriage(suit));
                    }
                }
            }
            if self.can_exchange_trump(seat) {
                actions.push(Action::ExchangeTrump);
            }
            if self.can_close(seat) {
                actions.push(Action::CloseTalon);
            }
            actions.push(Action::Declare66);
        }
        actions
    }

    /// A deal that looks exactly the same to `seat`, with every card they
    /// can't see (the opponent's hand and the talon) shuffled anew. Cards the
    /// opponent has shown, by announcing or swapping, stay in their hand.
    pub fn reshuffled_for(&self, seat: Seat, seed: u64) -> Deal {
        let opponent = seat.other();
        let (mut hand, mut hidden): (Vec<Card>, Vec<Card>) = self.hands[opponent.index()]
            .iter()
            .partition(|&&card| self.has_shown(opponent, card));
        let unknown_in_hand = hidden.len();
        hidden.extend(&self.stock);

        // Start from a fixed order, so the real order can't show through...
        hand.sort();
        hidden.sort();
        shuffle(&mut hidden, seed);

        let mut deal = self.clone();
        deal.stock = hidden.split_off(unknown_in_hand);
        hand.extend(hidden);
        deal.hands[opponent.index()] = hand;
        deal
    }

    fn has_shown(&self, seat: Seat, card: Card) -> bool {
        let announced = matches!(card.rank, Rank::Kiraly | Rank::Felso) && self.marriages.contains(&(seat, card.suit));
        announced || self.exchanged == Some((seat, card))
    }

    // ---- actions -------------------------------------------------------

    pub fn apply(&mut self, seat: Seat, action: Action) -> Result<(), RuleError> {
        if self.result.is_some() {
            return Err(RuleError::DealOver);
        }
        if self.turn != seat {
            return Err(RuleError::NotYourTurn);
        }
        match action {
            Action::Play(card) => self.play(seat, card),
            Action::Marriage(suit) => {
                if !self.on_lead(seat) || self.pending_marriage.is_some() {
                    return Err(RuleError::NotOnLead);
                }
                if !self.marriage_available(seat, suit) {
                    return Err(RuleError::NoSuchMarriage);
                }
                let value = if suit == self.trump { 40 } else { 20 };
                self.marriage_points[seat.index()] += value;
                self.marriages.push((seat, suit));
                self.pending_marriage = Some(suit);
                Ok(())
            }
            Action::ExchangeTrump => {
                if !self.can_exchange_trump(seat) {
                    return Err(RuleError::CannotExchangeTrump);
                }
                let jack = Card::new(self.trump, Rank::Also);
                let hand = &mut self.hands[seat.index()];
                let pos = hand.iter().position(|&c| c == jack).unwrap();
                let taken = self.trump_card.replace(jack).unwrap();
                hand[pos] = taken;
                self.exchanged = Some((seat, taken));
                Ok(())
            }
            Action::CloseTalon => {
                if !self.can_close(seat) {
                    return Err(RuleError::CannotCloseTalon);
                }
                self.closed = Some(Closure {
                    by: seat,
                    opponent_tricks_at_close: self.tricks[seat.other().index()],
                });
                Ok(())
            }
            Action::Declare66 => {
                if !self.on_lead(seat) {
                    return Err(RuleError::NotOnLead);
                }
                self.finish_by_claim(seat);
                Ok(())
            }
        }
    }

    fn play(&mut self, seat: Seat, card: Card) -> Result<(), RuleError> {
        let i = seat.index();
        if !self.hands[i].contains(&card) {
            return Err(RuleError::CardNotInHand);
        }
        if !self.playable_cards(seat).contains(&card) {
            return Err(if self.pending_marriage.is_some() && self.lead.is_none() {
                RuleError::MustLeadMarriageCard
            } else {
                RuleError::IllegalCard
            });
        }
        self.hands[i].retain(|&c| c != card);

        let Some((leader, led)) = self.lead.take() else {
            self.pending_marriage = None;
            self.lead = Some((seat, card));
            self.turn = seat.other();
            return Ok(());
        };

        let winner = if card.suit == led.suit {
            if card.rank > led.rank { seat } else { leader }
        } else if card.suit == self.trump {
            seat
        } else {
            leader
        };
        let w = winner.index();
        self.won[w].push(led);
        self.won[w].push(card);
        self.tricks[w] += 1;
        self.last_trick = Some(Trick {
            leader,
            led,
            reply: card,
            winner,
        });
        self.turn = winner;

        if self.closed.is_none() && self.trump_card.is_some() {
            // Winner draws first; the loser takes the trump card when the
            // face-down talon runs out.
            for s in [winner, winner.other()] {
                let drawn = if self.stock.is_empty() {
                    self.trump_card.take().unwrap()
                } else {
                    self.stock.remove(0)
                };
                self.hands[s.index()].push(drawn);
            }
        }

        if self.hands[0].is_empty() && self.hands[1].is_empty() {
            self.finish_after_last_trick(winner);
        }
        Ok(())
    }

    // ---- scoring -------------------------------------------------------

    /// Game points for beating `loser` normally: 3 if they took no trick,
    /// 2 if they have fewer than 33 points, else 1.
    fn normal_game_points(&self, loser: Seat) -> u32 {
        if self.tricks[loser.index()] == 0 {
            3
        } else if self.points(loser) < SCHNEIDER_POINTS {
            2
        } else {
            1
        }
    }

    /// Game points the closer's opponent gets when the closer fails.
    // RULE GUESS: 2, or 3 if the opponent had taken no trick at the moment
    // of closing (as in Austrian Schnapsen).
    fn closer_failed_game_points(c: Closure) -> u32 {
        if c.opponent_tricks_at_close == 0 { 3 } else { 2 }
    }

    fn finish_by_claim(&mut self, claimant: Seat) {
        let opp = claimant.other();
        let (winner, mut game_points, reason) = if self.points(claimant) >= WINNING_POINTS {
            (
                claimant,
                self.normal_game_points(opp),
                EndReason::Reached66 { by: claimant },
            )
        } else {
            // RULE GUESS: a false claim gives the opponent 2 game points,
            // or 3 if the opponent has not taken a trick yet.
            let gp = if self.tricks[opp.index()] == 0 { 3 } else { 2 };
            (opp, gp, EndReason::FalseClaim { by: claimant })
        };
        // If the loser had closed the talon, the winner gets at least the
        // closer-failed penalty.
        if let Some(c) = self.closed
            && c.by != winner
        {
            game_points = game_points.max(Self::closer_failed_game_points(c));
        }
        self.set_result(winner, game_points, reason);
    }

    fn finish_after_last_trick(&mut self, last_winner: Seat) {
        // RULE GUESS: reaching 66 with the last trick counts as a claim.
        if self.points(last_winner) >= WINNING_POINTS {
            self.finish_by_claim(last_winner);
            return;
        }
        match self.closed {
            Some(c) => {
                let gp = Self::closer_failed_game_points(c);
                self.set_result(c.by.other(), gp, EndReason::CloserFailed { by: c.by });
            }
            None => {
                // RULE GUESS: game points use the usual 1/2/3 scale.
                let gp = self.normal_game_points(last_winner.other());
                self.set_result(last_winner, gp, EndReason::LastTrick);
            }
        }
    }

    fn set_result(&mut self, winner: Seat, game_points: u32, reason: EndReason) {
        self.result = Some(DealResult {
            winner,
            game_points,
            reason,
            points: [self.points(Seat::A), self.points(Seat::B)],
        });
        self.lead = None;
        self.pending_marriage = None;
    }
}
