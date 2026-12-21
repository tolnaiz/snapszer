use snapszer_engine::bot::choose_action;
use snapszer_engine::*;

/// Plays a few random-looking moves so the tests see all stages of a deal.
fn deal_after(seed: u64, moves: usize) -> Deal {
    let mut deal = Deal::new(shuffled_deck(seed), Seat::A);
    for step in 0..moves {
        if deal.is_over() {
            break;
        }
        let seat = deal.turn();
        let actions: Vec<Action> = deal
            .legal_actions(seat)
            .into_iter()
            .filter(|&action| action != Action::Declare66)
            .collect();
        deal.apply(seat, actions[(seed as usize + step) % actions.len()])
            .unwrap();
    }
    deal
}

#[test]
fn the_computer_cannot_peek_at_hidden_cards() {
    for seed in 0..30 {
        let deal = deal_after(seed, seed as usize % 12);
        if deal.is_over() {
            continue;
        }
        let seat = deal.turn();
        let same_view = deal.reshuffled_for(seat, 99);

        assert_eq!(choose_action(&deal, seat, seed), choose_action(&same_view, seat, seed));
    }
}

#[test]
fn reshuffling_keeps_everything_the_player_can_see() {
    for seed in 0..200 {
        let deal = deal_after(seed, seed as usize % 16);
        let seat = deal.turn();
        let other = seat.other();
        let shuffled = deal.reshuffled_for(seat, seed);

        assert_eq!(shuffled.hand(seat), deal.hand(seat));
        assert_eq!(shuffled.hand(other).len(), deal.hand(other).len());
        assert_eq!(shuffled.stock_len(), deal.stock_len());
        for &(announcer, suit) in deal.marriages() {
            for card in [Card::new(suit, Rank::Kiraly), Card::new(suit, Rank::Felso)] {
                if announcer == other && deal.hand(other).contains(&card) {
                    assert!(shuffled.hand(other).contains(&card));
                }
            }
        }
    }
}

#[test]
fn a_swapped_trump_card_stays_with_the_opponent() {
    let (mut deal, taken) = (0..)
        .find_map(|seed| {
            let deal = Deal::new(shuffled_deck(seed), Seat::A);
            let jack = Card::new(deal.trump(), Rank::Also);
            let taken = deal.trump_card().unwrap();
            deal.hand(Seat::B).contains(&jack).then_some((deal, taken))
        })
        .unwrap();
    deal.apply(Seat::B, Action::ExchangeTrump).unwrap();

    for seed in 0..50 {
        assert!(deal.reshuffled_for(Seat::A, seed).hand(Seat::B).contains(&taken));
    }
}

#[test]
fn the_computer_claims_66_as_soon_as_it_has_it() {
    for seed in 0..100 {
        let deal = deal_after(seed, 14);
        let seat = deal.turn();
        if !deal.is_over() && deal.lead().is_none() && deal.points(seat) >= 66 {
            assert_eq!(choose_action(&deal, seat, seed), Action::Declare66);
        }
    }
}

#[test]
fn the_computer_beats_a_player_who_picks_cards_at_random() {
    let mut scores = [0, 0];
    for seed in 0..40 {
        let dealer = if seed % 2 == 0 { Seat::A } else { Seat::B };
        let mut deal = Deal::new(shuffled_deck(seed), dealer);
        for step in 0.. {
            if let Some(result) = deal.result() {
                scores[result.winner.index()] += result.game_points;
                break;
            }
            let seat = deal.turn();
            let action = if seat == Seat::A {
                choose_action(&deal, seat, seed + step)
            } else if deal.lead().is_none() && deal.points(seat) >= 66 {
                Action::Declare66
            } else {
                let cards = deal.playable_cards(seat);
                Action::Play(cards[(seed + 7 * step) as usize % cards.len()])
            };
            deal.apply(seat, action).unwrap();
        }
    }

    assert!(
        scores[0] > 3 * scores[1],
        "computer {} vs random {}",
        scores[0],
        scores[1]
    );
}
