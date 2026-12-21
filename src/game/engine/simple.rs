//! PLACEHOLDER rules engine so the lobby and table can be played end to end.
//!
//! This is intentionally simple and is expected to be replaced by the real
//! rules engine, which only has to implement [`super::Game`]. Rule details
//! marked `GUESS` are assumptions that the real engine should settle.

use rand::Rng;
use rand::seq::SliceRandom;

use super::*;

/// GUESS: a match is played to 7 game points.
pub const MATCH_TARGET: u32 = 7;
/// GUESS: closing or swapping the trump jack needs at least this many
/// face-down cards still in the talon (on top of the face-up trump).
const MIN_STOCK_FOR_CLOSE_OR_SWAP: usize = 2;

struct ClosedInfo {
    by: Seat,
    opponent_points: u32,
    opponent_tricks: usize,
}

struct Deal {
    hands: [Vec<Card>; 2],
    /// Face-down talon; the top is the end of the vec.
    stock: Vec<Card>,
    trump_card: Option<Card>,
    trump: Suit,
    closed: Option<ClosedInfo>,
    trick: Vec<PlayedCard>,
    last_trick: Option<Vec<PlayedCard>>,
    turn: Seat,
    points: [u32; 2],
    tricks: [usize; 2],
    /// Marriage points announced before the player had won a trick.
    pending: [u32; 2],
    marriages: Vec<Marriage>,
}

pub struct SimpleMatch {
    match_score: [u32; 2],
    dealer: Seat,
    deal: Deal,
    phase: Phase,
}

fn full_deck() -> Vec<Card> {
    let mut d = Vec::with_capacity(20);
    for suit in Suit::ALL {
        for rank in Rank::ALL {
            d.push(Card { suit, rank });
        }
    }
    d
}

impl Deal {
    fn new(dealer: Seat, rng: &mut impl Rng) -> Self {
        let mut deck = full_deck();
        deck.shuffle(rng);
        let h0: Vec<Card> = deck.drain(..5).collect();
        let h1: Vec<Card> = deck.drain(..5).collect();
        let trump_card = deck.remove(0);
        Deal {
            hands: [h0, h1],
            stock: deck,
            trump: trump_card.suit,
            trump_card: Some(trump_card),
            closed: None,
            trick: Vec::new(),
            last_trick: None,
            turn: 1 - dealer,
            points: [0; 2],
            tricks: [0; 2],
            pending: [0; 2],
            marriages: Vec::new(),
        }
    }

    fn talon_count(&self) -> usize {
        self.stock.len() + self.trump_card.is_some() as usize
    }

    /// Strict rules (must follow, must head, must trump) apply once the talon
    /// is closed or used up.
    fn strict(&self) -> bool {
        self.closed.is_some() || self.talon_count() == 0
    }

    fn on_lead(&self, seat: Seat) -> bool {
        self.turn == seat && self.trick.is_empty()
    }

    fn legal_cards(&self, seat: Seat) -> Vec<Card> {
        if self.turn != seat {
            return vec![];
        }
        let hand = &self.hands[seat];
        let Some(led) = self.trick.first().map(|p| p.card) else {
            return hand.clone();
        };
        if !self.strict() {
            return hand.clone();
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
        hand.clone()
    }

    fn marriage_suits(&self, seat: Seat) -> Vec<Suit> {
        if !self.on_lead(seat) {
            return vec![];
        }
        let hand = &self.hands[seat];
        Suit::ALL
            .into_iter()
            .filter(|&s| {
                hand.contains(&Card {
                    suit: s,
                    rank: Rank::King,
                }) && hand.contains(&Card {
                    suit: s,
                    rank: Rank::Queen,
                })
            })
            .collect()
    }

    fn can_close(&self, seat: Seat) -> bool {
        self.on_lead(seat)
            && self.closed.is_none()
            && self.trump_card.is_some()
            && self.stock.len() >= MIN_STOCK_FOR_CLOSE_OR_SWAP
    }

    fn can_exchange(&self, seat: Seat) -> bool {
        self.can_close(seat)
            && self.hands[seat].contains(&Card {
                suit: self.trump,
                rank: Rank::Jack,
            })
    }

    fn beats(&self, challenger: Card, current: Card) -> bool {
        if challenger.suit == current.suit {
            challenger.rank > current.rank
        } else {
            challenger.suit == self.trump
        }
    }

    fn draw(&mut self, seat: Seat) {
        if let Some(c) = self.stock.pop() {
            self.hands[seat].push(c);
        } else if let Some(c) = self.trump_card.take() {
            self.hands[seat].push(c);
        }
    }
}

/// Game points for the winner, given the loser's card points and trick count.
fn game_points(loser_points: u32, loser_tricks: usize) -> u32 {
    if loser_tricks == 0 {
        3
    } else if loser_points < 33 {
        2
    } else {
        1
    }
}

impl SimpleMatch {
    pub fn new(dealer: Seat) -> Self {
        Self::with_rng(dealer, &mut rand::rng())
    }

    pub fn with_rng(dealer: Seat, rng: &mut impl Rng) -> Self {
        SimpleMatch {
            match_score: [0; 2],
            dealer,
            deal: Deal::new(dealer, rng),
            phase: Phase::Playing,
        }
    }

    fn finish_deal(&mut self, winner: Seat, reason: &str) {
        let loser = 1 - winner;
        let d = &self.deal;
        let gp = match &d.closed {
            // The closer made it: score from the opponent's state at closing time.
            Some(c) if c.by == winner => game_points(c.opponent_points, c.opponent_tricks),
            // GUESS: a failed close gives the opponent 3 if they had no trick
            // when the talon was closed, otherwise 2.
            Some(c) => {
                if c.opponent_tricks == 0 {
                    3
                } else {
                    2
                }
            }
            None => game_points(d.points[loser], d.tricks[loser]),
        };
        self.match_score[winner] += gp;
        let result = DealResult {
            winner,
            game_points: gp,
            points: d.points,
            reason: reason.to_string(),
        };
        self.phase = if self.match_score[winner] >= MATCH_TARGET {
            Phase::MatchOver(result)
        } else {
            Phase::DealOver(result)
        };
    }

    fn lead(&mut self, seat: Seat, card: Card) {
        let d = &mut self.deal;
        d.hands[seat].retain(|c| *c != card);
        d.trick.push(PlayedCard { seat, card });
        d.turn = 1 - seat;
    }

    fn follow(&mut self, seat: Seat, card: Card) {
        let d = &mut self.deal;
        d.hands[seat].retain(|c| *c != card);
        d.trick.push(PlayedCard { seat, card });
        let lead = d.trick[0];
        let winner = if d.beats(card, lead.card) { seat } else { lead.seat };
        let won: u32 = d.trick.iter().map(|p| p.card.rank.points()).sum();
        d.points[winner] += won + d.pending[winner];
        d.pending[winner] = 0;
        d.tricks[winner] += 1;
        d.last_trick = Some(std::mem::take(&mut d.trick));
        d.turn = winner;

        // GUESS: reaching 66 ends the deal automatically (no explicit "enough" call).
        if d.points[winner] >= 66 {
            self.finish_deal(winner, "reached 66");
            return;
        }
        if d.closed.is_none() {
            d.draw(winner);
            d.draw(1 - winner);
        }
        if d.hands[0].is_empty() && d.hands[1].is_empty() {
            match d.closed.as_ref().map(|c| c.by) {
                Some(closer) => self.finish_deal(1 - closer, "won because the closer did not reach 66"),
                None => self.finish_deal(winner, "won the last trick"),
            }
        }
    }
}

impl Game for SimpleMatch {
    fn view(&self, seat: Seat) -> PlayerView {
        let d = &self.deal;
        let playing = self.phase == Phase::Playing;
        let mut hand = d.hands[seat].clone();
        hand.sort_by_key(|c| (c.suit as u8, c.rank));
        PlayerView {
            seat,
            hand,
            opponent_hand_count: d.hands[1 - seat].len(),
            trump_suit: d.trump,
            trump_card: d.trump_card,
            talon_count: d.talon_count(),
            closed_by: d.closed.as_ref().map(|c| c.by),
            trick: d.trick.clone(),
            last_trick: d.last_trick.clone(),
            turn: playing.then_some(d.turn),
            dealer: self.dealer,
            my_points: d.points[seat],
            my_tricks: d.tricks[seat],
            opponent_tricks: d.tricks[1 - seat],
            marriages: d.marriages.clone(),
            match_score: self.match_score,
            match_target: MATCH_TARGET,
            phase: self.phase.clone(),
            legal_cards: if playing { d.legal_cards(seat) } else { vec![] },
            can_close: playing && d.can_close(seat),
            can_exchange: playing && d.can_exchange(seat),
            can_announce: if playing { d.marriage_suits(seat) } else { vec![] },
        }
    }

    fn apply(&mut self, seat: Seat, action: Action) -> Result<(), String> {
        if seat > 1 {
            return Err("bad seat".into());
        }
        if let Action::NextDeal = action {
            return match self.phase {
                Phase::Playing => Err("the deal is still running".into()),
                Phase::DealOver(_) | Phase::MatchOver(_) => {
                    if matches!(self.phase, Phase::MatchOver(_)) {
                        self.match_score = [0; 2];
                    }
                    self.dealer = 1 - self.dealer;
                    self.deal = Deal::new(self.dealer, &mut rand::rng());
                    self.phase = Phase::Playing;
                    Ok(())
                }
            };
        }
        if self.phase != Phase::Playing {
            return Err("the deal is over".into());
        }
        if self.deal.turn != seat {
            return Err("not your turn".into());
        }
        match action {
            Action::Play(card) => {
                if !self.deal.legal_cards(seat).contains(&card) {
                    return Err("you cannot play that card now".into());
                }
                if self.deal.trick.is_empty() {
                    self.lead(seat, card);
                } else {
                    self.follow(seat, card);
                }
            }
            Action::Announce(card) => {
                if !matches!(card.rank, Rank::King | Rank::Queen)
                    || !self.deal.marriage_suits(seat).contains(&card.suit)
                {
                    return Err("you cannot announce that marriage".into());
                }
                let d = &mut self.deal;
                let pts = if card.suit == d.trump { 40 } else { 20 };
                d.marriages.push(Marriage {
                    seat,
                    suit: card.suit,
                    points: pts,
                });
                // GUESS: marriage points only count once you have won a trick.
                if d.tricks[seat] > 0 {
                    d.points[seat] += pts;
                    if d.points[seat] >= 66 {
                        self.finish_deal(seat, "reached 66 with a marriage");
                        return Ok(());
                    }
                } else {
                    d.pending[seat] += pts;
                }
                self.lead(seat, card);
            }
            Action::CloseTalon => {
                if !self.deal.can_close(seat) {
                    return Err("you cannot close the talon now".into());
                }
                let d = &mut self.deal;
                d.closed = Some(ClosedInfo {
                    by: seat,
                    opponent_points: d.points[1 - seat],
                    opponent_tricks: d.tricks[1 - seat],
                });
            }
            Action::ExchangeTrumpJack => {
                if !self.deal.can_exchange(seat) {
                    return Err("you cannot swap the trump jack now".into());
                }
                let d = &mut self.deal;
                let jack = Card {
                    suit: d.trump,
                    rank: Rank::Jack,
                };
                d.hands[seat].retain(|c| *c != jack);
                let old = d.trump_card.replace(jack).expect("checked by can_exchange");
                d.hands[seat].push(old);
            }
            Action::NextDeal => unreachable!(),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    /// Plays whole matches with the first legal card and checks invariants.
    #[test]
    fn random_matches_finish() {
        for seed in 0..50 {
            let mut rng = StdRng::seed_from_u64(seed);
            let mut m = SimpleMatch::with_rng((seed % 2) as Seat, &mut rng);
            let mut steps = 0;
            loop {
                steps += 1;
                assert!(steps < 10_000);
                let v0 = m.view(0);
                match v0.phase {
                    Phase::MatchOver(_) => break,
                    Phase::DealOver(_) => {
                        m.apply(0, Action::NextDeal).unwrap();
                        continue;
                    }
                    Phase::Playing => {}
                }
                let seat = v0.turn.unwrap();
                let v = m.view(seat);
                // Hands never leak.
                assert_eq!(m.view(1 - seat).opponent_hand_count, v.hand.len());
                let total = v.hand.len()
                    + v.opponent_hand_count
                    + v.talon_count
                    + v.trick.len()
                    + 2 * (v.my_tricks + v.opponent_tricks);
                assert_eq!(total, 20);
                let card = *v.legal_cards.first().unwrap();
                if let Some(&s) = v.can_announce.first() {
                    m.apply(
                        seat,
                        Action::Announce(Card {
                            suit: s,
                            rank: Rank::King,
                        }),
                    )
                    .unwrap();
                } else {
                    m.apply(seat, Action::Play(card)).unwrap();
                }
            }
            let v = m.view(0);
            assert!(v.match_score.iter().any(|&s| s >= MATCH_TARGET));
        }
    }

    #[test]
    fn rejects_out_of_turn() {
        let m0 = SimpleMatch::new(0);
        let mut m = m0;
        // Dealer is seat 0, so seat 1 leads.
        let card = m.view(0).hand[0];
        assert!(m.apply(0, Action::Play(card)).is_err());
    }
}
