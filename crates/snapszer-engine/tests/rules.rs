use Rank::*;
use Seat::{A, B};
use Suit::*;
use snapszer_engine::*;

fn c(s: Suit, r: Rank) -> Card {
    Card::new(s, r)
}

/// Build a deck so that, with B dealing, A (forehand) gets `a`, B gets `b`,
/// `trump` is turned up and the talon starts with `stock` followed by the
/// remaining cards in pack order.
fn deck(a: [Card; 5], b: [Card; 5], trump: Card, stock: &[Card]) -> Vec<Card> {
    let mut d = Vec::new();
    d.extend_from_slice(&a[0..3]);
    d.extend_from_slice(&b[0..3]);
    d.push(trump);
    d.extend_from_slice(&a[3..5]);
    d.extend_from_slice(&b[3..5]);
    d.extend_from_slice(stock);
    for card in full_deck() {
        if !d.contains(&card) {
            d.push(card);
        }
    }
    assert_eq!(d.len(), 20);
    d
}

fn deal(a: [Card; 5], b: [Card; 5], trump: Card, stock: &[Card]) -> Deal {
    Deal::new(deck(a, b, trump, stock), B)
}

/// A standard layout: trump is Makk.
fn standard() -> Deal {
    deal(
        [
            c(Piros, Asz),
            c(Piros, Tizes),
            c(Tok, Kiraly),
            c(Tok, Felso),
            c(Makk, Also),
        ],
        [
            c(Piros, Kiraly),
            c(Zold, Asz),
            c(Zold, Tizes),
            c(Makk, Felso),
            c(Tok, Also),
        ],
        c(Makk, Asz),
        &[c(Zold, Kiraly), c(Zold, Felso)],
    )
}

fn play(d: &mut Deal, s: Seat, card: Card) {
    d.apply(s, Action::Play(card)).unwrap();
}

#[test]
fn pack_has_20_cards_worth_120() {
    let pack = full_deck();
    assert_eq!(pack.len(), 20);
    assert_eq!(pack.iter().map(|c| c.points()).sum::<u32>(), 120);
}

#[test]
fn shuffle_is_deterministic_permutation() {
    let mut a = shuffled_deck(42);
    assert_eq!(a, shuffled_deck(42));
    assert_ne!(a, shuffled_deck(43));
    a.sort();
    let mut full = full_deck();
    full.sort();
    assert_eq!(a, full);
}

#[test]
fn dealing_gives_five_each_and_a_trump() {
    let d = standard();
    assert_eq!(d.hand(A).len(), 5);
    assert_eq!(d.hand(B).len(), 5);
    assert_eq!(d.stock_len(), 9);
    assert_eq!(d.trump(), Makk);
    assert_eq!(d.trump_card(), Some(c(Makk, Asz)));
    assert_eq!(d.turn(), A, "non-dealer leads first");
    assert!(d.hand(A).contains(&c(Tok, Felso)));
    assert!(d.hand(B).contains(&c(Tok, Also)));
}

#[test]
fn open_talon_no_need_to_follow_and_draw_order() {
    let mut d = standard();
    play(&mut d, A, c(Piros, Asz));
    // B may throw any card while the talon is open.
    assert_eq!(d.playable_cards(B).len(), 5);
    play(&mut d, B, c(Zold, Tizes));
    let t = d.last_trick().unwrap();
    assert_eq!(t.winner, A);
    assert_eq!(d.points(A), 21);
    // Winner draws first.
    assert!(d.hand(A).contains(&c(Zold, Kiraly)));
    assert!(d.hand(B).contains(&c(Zold, Felso)));
    assert_eq!(d.stock_len(), 7);
    assert_eq!(d.turn(), A);
}

#[test]
fn higher_card_of_led_suit_and_trump_win() {
    let mut d = standard();
    play(&mut d, A, c(Piros, Tizes));
    play(&mut d, B, c(Piros, Kiraly));
    assert_eq!(d.last_trick().unwrap().winner, A, "ten beats king");

    play(&mut d, A, c(Tok, Kiraly));
    play(&mut d, B, c(Makk, Felso));
    assert_eq!(d.last_trick().unwrap().winner, B, "trump wins");
    assert_eq!(d.turn(), B);
}

#[test]
fn cannot_play_out_of_turn_or_cards_not_held() {
    let mut d = standard();
    assert_eq!(d.apply(B, Action::Play(c(Zold, Asz))), Err(RuleError::NotYourTurn));
    assert_eq!(d.apply(A, Action::Play(c(Zold, Asz))), Err(RuleError::CardNotInHand));
}

#[test]
fn marriage_must_lead_and_counts_after_first_trick() {
    let mut d = standard();
    assert!(d.legal_actions(A).contains(&Action::Marriage(Tok)));
    d.apply(A, Action::Marriage(Tok)).unwrap();
    assert_eq!(d.announced_marriage_points(A), 20);
    assert_eq!(d.points(A), 0, "no trick yet");
    assert_eq!(
        d.apply(A, Action::Play(c(Piros, Asz))),
        Err(RuleError::MustLeadMarriageCard)
    );
    assert_eq!(d.playable_cards(A).len(), 2);
    play(&mut d, A, c(Tok, Kiraly));
    play(&mut d, B, c(Tok, Also));
    assert_eq!(d.points(A), 20 + 4 + 2);
}

#[test]
fn trump_marriage_is_worth_40() {
    let mut d = deal(
        [
            c(Makk, Kiraly),
            c(Makk, Felso),
            c(Piros, Asz),
            c(Piros, Tizes),
            c(Tok, Asz),
        ],
        [
            c(Zold, Asz),
            c(Zold, Tizes),
            c(Zold, Kiraly),
            c(Zold, Felso),
            c(Zold, Also),
        ],
        c(Makk, Asz),
        &[],
    );
    d.apply(A, Action::Marriage(Makk)).unwrap();
    play(&mut d, A, c(Makk, Felso));
    play(&mut d, B, c(Zold, Also));
    assert_eq!(d.points(A), 40 + 3 + 2);
}

#[test]
fn only_the_leader_may_announce_a_marriage() {
    let mut d = deal(
        [
            c(Piros, Asz),
            c(Piros, Tizes),
            c(Tok, Asz),
            c(Tok, Tizes),
            c(Zold, Also),
        ],
        [
            c(Zold, Kiraly),
            c(Zold, Felso),
            c(Makk, Kiraly),
            c(Makk, Felso),
            c(Tok, Also),
        ],
        c(Piros, Also),
        &[],
    );
    play(&mut d, A, c(Piros, Asz));
    assert_eq!(d.apply(B, Action::Marriage(Zold)), Err(RuleError::NotOnLead));
}

#[test]
fn exchange_trump_jack() {
    let mut d = standard();
    assert!(d.legal_actions(A).contains(&Action::ExchangeTrump));
    d.apply(A, Action::ExchangeTrump).unwrap();
    assert!(d.hand(A).contains(&c(Makk, Asz)));
    assert!(!d.hand(A).contains(&c(Makk, Also)));
    assert_eq!(d.trump_card(), Some(c(Makk, Also)));
    assert_eq!(d.apply(A, Action::ExchangeTrump), Err(RuleError::CannotExchangeTrump));
    // Not allowed for the player answering a trick.
    play(&mut d, A, c(Piros, Asz));
    assert_eq!(d.apply(B, Action::ExchangeTrump), Err(RuleError::CannotExchangeTrump));
}

#[test]
fn closing_stops_drawing_and_forces_follow_and_beat() {
    let mut d = standard();
    d.apply(A, Action::CloseTalon).unwrap();
    assert!(d.strict());
    assert_eq!(d.closed().unwrap().by, A);
    play(&mut d, A, c(Tok, Felso));
    // B holds Tok Also only in Tok: lower, must still follow suit.
    assert_eq!(d.playable_cards(B), vec![c(Tok, Also)]);
    assert_eq!(d.apply(B, Action::Play(c(Zold, Asz))), Err(RuleError::IllegalCard));
    play(&mut d, B, c(Tok, Also));
    assert_eq!(d.hand(A).len(), 4, "no drawing after closing");
    assert_eq!(d.stock_len(), 9);
    assert_eq!(d.apply(A, Action::CloseTalon), Err(RuleError::CannotCloseTalon));
}

#[test]
fn strict_must_beat_when_able() {
    let mut d = deal(
        [
            c(Piros, Kiraly),
            c(Tok, Asz),
            c(Tok, Tizes),
            c(Tok, Kiraly),
            c(Tok, Felso),
        ],
        [
            c(Piros, Asz),
            c(Piros, Felso),
            c(Zold, Asz),
            c(Makk, Also),
            c(Makk, Felso),
        ],
        c(Makk, Asz),
        &[],
    );
    d.apply(A, Action::CloseTalon).unwrap();
    play(&mut d, A, c(Piros, Kiraly));
    assert_eq!(d.playable_cards(B), vec![c(Piros, Asz)], "must beat");
}

#[test]
fn strict_must_trump_when_void() {
    let mut d = deal(
        [
            c(Piros, Kiraly),
            c(Tok, Asz),
            c(Tok, Tizes),
            c(Tok, Kiraly),
            c(Tok, Felso),
        ],
        [
            c(Zold, Tizes),
            c(Zold, Felso),
            c(Zold, Asz),
            c(Makk, Also),
            c(Makk, Felso),
        ],
        c(Makk, Asz),
        &[],
    );
    d.apply(A, Action::CloseTalon).unwrap();
    play(&mut d, A, c(Piros, Kiraly));
    let mut p = d.playable_cards(B);
    p.sort();
    assert_eq!(p, vec![c(Makk, Also), c(Makk, Felso)]);
}

#[test]
fn last_draw_loser_takes_trump_card_then_strict() {
    let mut d = standard();
    // Play four tricks: stock goes 9 -> 1 face-down card + trump card.
    for _ in 0..4 {
        let s = d.turn();
        let lead = d.playable_cards(s)[0];
        play(&mut d, s, lead);
        let o = s.other();
        let reply = d.playable_cards(o)[0];
        play(&mut d, o, reply);
    }
    assert_eq!(d.stock_len(), 1);
    assert!(d.trump_card().is_some());
    let s = d.turn();
    let lead = d.playable_cards(s)[0];
    play(&mut d, s, lead);
    let reply = d.playable_cards(s.other())[0];
    play(&mut d, s.other(), reply);
    let t = d.last_trick().unwrap();
    assert!(
        d.hand(t.winner.other()).contains(&c(Makk, Asz)),
        "loser takes the trump card"
    );
    assert_eq!(d.trump_card(), None);
    assert!(d.strict());
    assert!(!d.legal_actions(d.turn()).contains(&Action::CloseTalon));
}

#[test]
fn declare_66_scores_by_opponent_points() {
    // A wins tricks with big cards, opponent has no trick: 3 game points.
    let mut d = deal(
        [c(Piros, Asz), c(Piros, Tizes), c(Tok, Asz), c(Tok, Tizes), c(Zold, Asz)],
        [
            c(Piros, Also),
            c(Tok, Also),
            c(Zold, Also),
            c(Piros, Felso),
            c(Tok, Felso),
        ],
        c(Makk, Also),
        &[c(Zold, Tizes), c(Zold, Felso), c(Makk, Asz), c(Makk, Tizes)],
    );
    // A: Piros Asz + Piros Also = 13
    play(&mut d, A, c(Piros, Asz));
    play(&mut d, B, c(Piros, Also));
    // A drew Zold Tizes; A: Tok Asz + Tok Also = 26
    play(&mut d, A, c(Tok, Asz));
    play(&mut d, B, c(Tok, Also));
    // A: Zold Asz + Zold Also = 26 -> 39+13 = 52 total so far: 13+13+13
    play(&mut d, A, c(Zold, Asz));
    play(&mut d, B, c(Zold, Also));
    assert_eq!(d.points(A), 39);
    play(&mut d, A, c(Piros, Tizes));
    play(&mut d, B, c(Piros, Felso));
    assert_eq!(d.points(A), 52);
    play(&mut d, A, c(Tok, Tizes));
    play(&mut d, B, c(Tok, Felso));
    assert_eq!(d.points(A), 65);
    // Not yet 66: a false claim gives B 3 (B has no trick).
    let mut copy = d.clone();
    copy.apply(A, Action::Declare66).unwrap();
    let r = copy.result().unwrap();
    assert_eq!((r.winner, r.game_points), (B, 3));
    assert!(matches!(r.reason, EndReason::FalseClaim { by: A }));

    let lead = c(Zold, Tizes);
    assert!(d.hand(A).contains(&lead));
    play(&mut d, A, lead);
    let reply = d.playable_cards(B)[0];
    play(&mut d, B, reply);
    assert_eq!(d.last_trick().unwrap().winner, A, "B threw {reply}");
    assert!(d.points(A) >= 66);
    d.apply(A, Action::Declare66).unwrap();
    let r = d.result().unwrap();
    assert_eq!((r.winner, r.game_points), (A, 3), "schwarz");
    assert!(d.apply(B, Action::Play(d.hand(B)[0])).is_err());
}

#[test]
fn closer_who_fails_gives_opponent_penalty() {
    let mut d = deal(
        [
            c(Piros, Also),
            c(Piros, Felso),
            c(Tok, Also),
            c(Tok, Felso),
            c(Zold, Also),
        ],
        [c(Piros, Asz), c(Piros, Tizes), c(Tok, Asz), c(Tok, Tizes), c(Zold, Asz)],
        c(Makk, Asz),
        &[],
    );
    d.apply(A, Action::CloseTalon).unwrap();
    while !d.is_over() {
        let s = d.turn();
        let card = d.playable_cards(s)[0];
        play(&mut d, s, card);
    }
    let r = d.result().unwrap();
    // B took every trick but only has 65: A still failed as closer, and B
    // had no trick when A closed.
    assert_eq!(r.points, [0, 65]);
    assert_eq!((r.winner, r.game_points), (B, 3));
    assert!(matches!(r.reason, EndReason::CloserFailed { by: A }));
}

// ---- randomised full games ------------------------------------------------

struct Lcg(u64);
impl Lcg {
    fn next(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) % n as u64) as usize
    }
}

/// Picks a random legal action, never a false claim, sometimes a real one.
fn random_action(d: &Deal, rng: &mut Lcg) -> (Seat, Action) {
    let s = d.turn();
    let mut actions = d.legal_actions(s);
    let can_claim = d.points(s) >= 66 && actions.contains(&Action::Declare66);
    actions.retain(|a| *a != Action::Declare66 || can_claim);
    if can_claim && rng.next(2) == 0 {
        return (s, Action::Declare66);
    }
    (s, actions[rng.next(actions.len())])
}

fn check_result(d: &Deal) {
    let r = d.result().unwrap();
    let loser = r.winner.other();
    assert!((1..=3).contains(&r.game_points));
    match r.reason {
        EndReason::Reached66 { by } => {
            assert_eq!(by, r.winner);
            assert!(r.points[by.index()] >= 66);
            let normal = if d.tricks(loser) == 0 {
                3
            } else if r.points[loser.index()] < 33 {
                2
            } else {
                1
            };
            match d.closed() {
                Some(cl) if cl.by == loser => assert!(r.game_points >= normal.max(2)),
                _ => assert_eq!(r.game_points, normal),
            }
        }
        EndReason::CloserFailed { by } => {
            assert_eq!(by, loser);
            assert!(r.game_points >= 2);
        }
        EndReason::LastTrick => {
            assert!(d.closed().is_none());
            assert_eq!(d.last_trick().unwrap().winner, r.winner);
            let cards: u32 = [A, B]
                .iter()
                .flat_map(|&s| d.won_cards(s).iter())
                .map(|c| c.points())
                .sum();
            assert_eq!(cards, 120);
        }
        EndReason::FalseClaim { .. } => panic!("random player never makes false claims"),
    }
}

#[test]
fn random_deals_always_finish_consistently() {
    for seed in 0..2000u64 {
        let mut rng = Lcg(seed ^ 0xdead_beef);
        let mut d = Deal::new(shuffled_deck(seed), if seed % 2 == 0 { A } else { B });
        let mut steps = 0;
        while !d.is_over() {
            let (s, a) = random_action(&d, &mut rng);
            d.apply(s, a).unwrap_or_else(|e| panic!("seed {seed}: {a:?} -> {e:?}"));
            assert_eq!(
                d.hand(A).len() as i32 - d.hand(B).len() as i32,
                match d.lead() {
                    Some((A, _)) => -1,
                    Some((B, _)) => 1,
                    None => 0,
                },
                "seed {seed}: hand sizes out of step"
            );
            steps += 1;
            assert!(steps < 100);
        }
        check_result(&d);
    }
}

#[test]
fn match_runs_to_target_with_alternating_dealer() {
    for seed in 0..200u64 {
        let mut rng = Lcg(seed);
        let mut m = Match::new(DEFAULT_TARGET, A, seed);
        let mut dealer = A;
        let mut deals = 0;
        while m.winner().is_none() {
            assert_eq!(m.deal().dealer(), dealer);
            while !m.deal().is_over() {
                let (s, a) = random_action(m.deal(), &mut rng);
                m.apply(s, a).unwrap();
            }
            if m.winner().is_none() {
                assert_eq!(m.next_deal(seed * 1000 + deals), Ok(()));
                dealer = dealer.other();
            }
            deals += 1;
        }
        let w = m.winner().unwrap();
        assert!(m.score(w) >= 7);
        assert!(m.score(w.other()) < 7);
        let total: u32 = m.history().iter().map(|r| r.game_points).sum();
        assert_eq!(total, m.score(A) + m.score(B));
        assert_eq!(m.next_deal(1), Err(MatchError::MatchOver));
        assert!(m.view(A).legal_actions.is_empty());
    }
}

#[test]
fn next_deal_refused_mid_deal_and_view_hides_opponent() {
    let mut m = Match::new(7, B, 9);
    assert_eq!(m.next_deal(1), Err(MatchError::DealInProgress));
    let v = m.view(A);
    assert_eq!(v.hand.len(), 5);
    assert_eq!(v.opponent_hand_len, 5);
    assert_eq!(v.turn, A);
    assert!(v.legal_actions.contains(&Action::Declare66));
    let json = serde_json::to_string(&v).unwrap();
    assert!(json.contains("\"legal_actions\""));
    let a = v.legal_actions[0];
    m.apply(A, a).unwrap();
}

#[test]
fn cards_serialize_with_english_names() {
    let json = serde_json::to_string(&c(Zold, Felso)).unwrap();
    assert_eq!(json, r#"{"suit":"leaves","rank":"queen"}"#);
}
