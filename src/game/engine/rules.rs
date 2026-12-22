//! Plays matches with the `snapszer-engine` crate behind the [`Game`] trait.

use snapszer_engine as engine;

use super::*;

pub struct RulesMatch {
    game: engine::Match,
}

impl RulesMatch {
    pub fn new(dealer: Seat, seed: u64) -> Self {
        RulesMatch {
            game: engine::Match::new(engine::DEFAULT_TARGET, seat_to_engine(dealer), seed),
        }
    }

    fn deal(&self) -> &engine::Deal {
        self.game.deal()
    }

    fn phase(&self) -> Phase {
        match self.deal().result() {
            None => Phase::Playing,
            Some(result) if self.game.winner().is_some() => Phase::MatchOver(deal_result(result)),
            Some(result) => Phase::DealOver(deal_result(result)),
        }
    }

    fn next_deal(&mut self) -> Result<(), String> {
        if !self.deal().is_over() {
            return Err("the deal is still running".into());
        }
        let dealer = self.deal().dealer().other();
        if self.game.winner().is_some() {
            self.game = engine::Match::new(self.game.target(), dealer, rand::random());
            return Ok(());
        }
        self.game.next_deal(rand::random()).map_err(|e| e.to_string())
    }

    /// Announcing a marriage and leading its card is one move in the UI. When
    /// the marriage itself lifts the player to 66, they win straight away.
    fn announce(&mut self, seat: engine::Seat, card: Card) -> Result<(), String> {
        if !matches!(card.rank, Rank::King | Rank::Queen) {
            return Err("lead the king or queen of the marriage".into());
        }
        let card = card_to_engine(card);
        let mut game = self.game.clone();
        game.apply(seat, engine::Action::Marriage(card.suit))
            .map_err(|e| e.to_string())?;
        let action = if game.deal().points(seat) >= engine::deal::WINNING_POINTS {
            engine::Action::Declare66
        } else {
            engine::Action::Play(card)
        };
        game.apply(seat, action).map_err(|e| e.to_string())?;
        self.game = game;
        Ok(())
    }
}

impl Game for RulesMatch {
    fn view(&self, seat: Seat) -> PlayerView {
        let me = seat_to_engine(seat);
        let d = self.deal();
        let playing = !d.is_over();
        let actions = if playing { d.legal_actions(me) } else { Vec::new() };
        let mut hand: Vec<Card> = d.hand(me).iter().copied().map(card_from_engine).collect();
        hand.sort_by_key(|c| (c.suit as u8, c.rank));

        PlayerView {
            seat,
            hand,
            opponent_hand_count: d.hand(me.other()).len(),
            trump_suit: suit_from_engine(d.trump()),
            trump_card: d.trump_card().map(card_from_engine),
            talon_count: d.stock_len() + usize::from(d.trump_card().is_some()),
            closed_by: d.closed().map(|c| seat_from_engine(c.by)),
            trick: d.lead().map(|(s, card)| vec![played(s, card)]).unwrap_or_default(),
            last_trick: d
                .last_trick()
                .map(|t| vec![played(t.leader, t.led), played(t.leader.other(), t.reply)]),
            turn: playing.then(|| seat_from_engine(d.turn())),
            dealer: seat_from_engine(d.dealer()),
            my_points: d.points(me),
            my_tricks: d.tricks(me) as usize,
            opponent_tricks: d.tricks(me.other()) as usize,
            marriages: d
                .marriages()
                .iter()
                .map(|&(s, suit)| Marriage {
                    seat: seat_from_engine(s),
                    suit: suit_from_engine(suit),
                    points: if suit == d.trump() { 40 } else { 20 },
                })
                .collect(),
            match_score: [self.game.score(engine::Seat::A), self.game.score(engine::Seat::B)],
            match_target: self.game.target(),
            phase: self.phase(),
            legal_cards: d.playable_cards(me).into_iter().map(card_from_engine).collect(),
            can_close: actions.contains(&engine::Action::CloseTalon),
            can_exchange: actions.contains(&engine::Action::ExchangeTrump),
            can_announce: actions
                .iter()
                .filter_map(|a| match a {
                    engine::Action::Marriage(suit) => Some(suit_from_engine(*suit)),
                    _ => None,
                })
                .collect(),
            can_declare_66: actions.contains(&engine::Action::Declare66),
        }
    }

    fn apply(&mut self, seat: Seat, action: Action) -> Result<(), String> {
        if seat > 1 {
            return Err("bad seat".into());
        }
        let seat = seat_to_engine(seat);
        let action = match action {
            Action::NextDeal => return self.next_deal(),
            Action::Announce(card) => return self.announce(seat, card),
            Action::Play(card) => engine::Action::Play(card_to_engine(card)),
            Action::CloseTalon => engine::Action::CloseTalon,
            Action::ExchangeTrumpJack => engine::Action::ExchangeTrump,
            Action::Declare66 => engine::Action::Declare66,
        };
        self.game.apply(seat, action).map(|_| ()).map_err(|e| e.to_string())
    }

    fn play_for_computer(&mut self, seat: Seat) -> Result<(), String> {
        let seat = seat_to_engine(seat);
        if self.deal().is_over() || self.deal().turn() != seat {
            return Err("it is not the computer's turn".into());
        }
        let action = engine::bot::choose_action(self.deal(), seat, rand::random());
        self.game.apply(seat, action).map(|_| ()).map_err(|e| e.to_string())
    }
}

fn deal_result(r: engine::DealResult) -> DealResult {
    let reason = match r.reason {
        engine::EndReason::Reached66 { .. } => "reached 66",
        engine::EndReason::FalseClaim { .. } => "won because 66 was claimed too early",
        engine::EndReason::CloserFailed { .. } => "won because the closer did not reach 66",
        // The loser can hold 66 here without having claimed it.
        engine::EndReason::LastTrick if r.points.iter().any(|&p| p >= engine::deal::WINNING_POINTS) => {
            "won the last trick, which decides the deal because nobody claimed 66"
        }
        engine::EndReason::LastTrick => "won the last trick, which decides the deal because nobody reached 66",
    };
    DealResult {
        winner: seat_from_engine(r.winner),
        game_points: r.game_points,
        points: r.points,
        reason: reason.to_string(),
    }
}

fn played(seat: engine::Seat, card: engine::Card) -> PlayedCard {
    PlayedCard {
        seat: seat_from_engine(seat),
        card: card_from_engine(card),
    }
}

fn seat_to_engine(seat: Seat) -> engine::Seat {
    if seat == 0 { engine::Seat::A } else { engine::Seat::B }
}

fn seat_from_engine(seat: engine::Seat) -> Seat {
    seat.index()
}

fn suit_to_engine(suit: Suit) -> engine::Suit {
    match suit {
        Suit::Hearts => engine::Suit::Piros,
        Suit::Bells => engine::Suit::Tok,
        Suit::Leaves => engine::Suit::Zold,
        Suit::Acorns => engine::Suit::Makk,
    }
}

fn suit_from_engine(suit: engine::Suit) -> Suit {
    match suit {
        engine::Suit::Piros => Suit::Hearts,
        engine::Suit::Tok => Suit::Bells,
        engine::Suit::Zold => Suit::Leaves,
        engine::Suit::Makk => Suit::Acorns,
    }
}

fn rank_to_engine(rank: Rank) -> engine::Rank {
    match rank {
        Rank::Jack => engine::Rank::Also,
        Rank::Queen => engine::Rank::Felso,
        Rank::King => engine::Rank::Kiraly,
        Rank::Ten => engine::Rank::Tizes,
        Rank::Ace => engine::Rank::Asz,
    }
}

fn rank_from_engine(rank: engine::Rank) -> Rank {
    match rank {
        engine::Rank::Also => Rank::Jack,
        engine::Rank::Felso => Rank::Queen,
        engine::Rank::Kiraly => Rank::King,
        engine::Rank::Tizes => Rank::Ten,
        engine::Rank::Asz => Rank::Ace,
    }
}

fn card_to_engine(card: Card) -> engine::Card {
    engine::Card::new(suit_to_engine(card.suit), rank_to_engine(card.rank))
}

fn card_from_engine(card: engine::Card) -> Card {
    Card {
        suit: suit_from_engine(card.suit),
        rank: rank_from_engine(card.rank),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays whole matches through the trait and checks what players see.
    #[test]
    fn random_matches_finish() {
        for seed in 0..50u64 {
            let mut m = RulesMatch::new((seed % 2) as Seat, seed);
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
                assert_eq!(m.view(1 - seat).opponent_hand_count, v.hand.len());
                let total = v.hand.len()
                    + v.opponent_hand_count
                    + v.talon_count
                    + v.trick.len()
                    + 2 * (v.my_tricks + v.opponent_tricks);
                assert_eq!(total, 20);
                let action = if v.can_declare_66 && v.my_points >= 66 {
                    Action::Declare66
                } else if let Some(&suit) = v.can_announce.first() {
                    Action::Announce(Card { suit, rank: Rank::King })
                } else {
                    Action::Play(v.legal_cards[0])
                };
                m.apply(seat, action).unwrap();
            }
            assert!(m.view(0).match_score.iter().any(|&s| s >= m.view(0).match_target));
        }
    }

    #[test]
    fn rejects_out_of_turn_and_announce_with_a_wrong_card() {
        let mut m = RulesMatch::new(0, 7);
        // Seat 0 deals, so seat 1 leads.
        let card = m.view(0).hand[0];
        assert!(m.apply(0, Action::Play(card)).is_err());
        let jack = Card {
            suit: Suit::Hearts,
            rank: Rank::Jack,
        };
        assert!(m.apply(1, Action::Announce(jack)).is_err());
    }

    #[test]
    fn a_false_claim_ends_the_deal_and_the_next_one_starts() {
        let mut m = RulesMatch::new(0, 3);
        assert!(m.apply(0, Action::NextDeal).is_err());
        // A false claim ends the deal at once.
        m.apply(1, Action::Declare66).unwrap();
        let Phase::DealOver(result) = m.view(0).phase else {
            panic!("deal should be over")
        };
        assert_eq!(result.winner, 0);
        m.apply(0, Action::NextDeal).unwrap();
        assert_eq!(m.view(0).phase, Phase::Playing);
        assert_eq!(m.view(0).dealer, 1);
    }

    fn last_trick_reason(points: [u32; 2]) -> String {
        deal_result(engine::DealResult {
            winner: engine::Seat::B,
            game_points: 1,
            reason: engine::EndReason::LastTrick,
            points,
        })
        .reason
    }

    #[test]
    fn last_trick_win_explains_that_nobody_reached_66() {
        assert_eq!(
            last_trick_reason([65, 55]),
            "won the last trick, which decides the deal because nobody reached 66"
        );
    }

    #[test]
    fn last_trick_win_mentions_an_unclaimed_66() {
        assert_eq!(
            last_trick_reason([66, 54]),
            "won the last trick, which decides the deal because nobody claimed 66"
        );
    }
}
