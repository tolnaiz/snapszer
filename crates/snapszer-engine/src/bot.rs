//! A computer player.
//!
//! It plays every legal move out on many deals that look the same from its
//! seat, and takes the move that wins the most game points on average. It
//! works on [`Deal::reshuffled_for`] copies only, so it can't peek.

use crate::card::{Card, Rank, splitmix64};
use crate::deal::{Action, Deal, Seat, WINNING_POINTS};

const SAMPLES: u32 = 200;

/// The move the computer makes for `seat`, who must be on turn in a running deal.
pub fn choose_action(deal: &Deal, seat: Seat, seed: u64) -> Action {
    let actions = deal.legal_actions(seat);
    let on_lead = deal.lead().is_none();
    if on_lead && deal.points(seat) >= WINNING_POINTS {
        return Action::Declare66;
    }
    if actions.contains(&Action::ExchangeTrump) {
        return Action::ExchangeTrump;
    }

    let mut candidates: Vec<(Action, i64)> = actions
        .into_iter()
        .filter(|&action| action != Action::Declare66)
        .map(|action| (action, 0))
        .collect();
    if candidates.len() == 1 {
        return candidates[0].0;
    }

    let mut state = seed;
    for _ in 0..SAMPLES {
        let sample = deal.reshuffled_for(seat, splitmix64(&mut state));
        for (action, score) in &mut candidates {
            *score += play_out(sample.clone(), seat, *action);
        }
    }

    candidates.into_iter().max_by_key(|&(_, score)| score).unwrap().0
}

/// Game points `seat` wins (or loses, if negative) when both players carry on
/// with the rule of thumb after `action`.
fn play_out(mut deal: Deal, seat: Seat, action: Action) -> i64 {
    let mut next = (seat, action);
    loop {
        deal.apply(next.0, next.1).expect("the computer only tries legal moves");
        if let Some(result) = deal.result() {
            let points = i64::from(result.game_points);
            return if result.winner == seat { points } else { -points };
        }
        let turn = deal.turn();
        next = (turn, rule_of_thumb(&deal, turn));
    }
}

fn rule_of_thumb(deal: &Deal, seat: Seat) -> Action {
    let cards = deal.playable_cards(seat);
    match deal.lead() {
        Some((_, led)) => Action::Play(reply(deal, &cards, led)),
        None => lead(deal, seat, &cards),
    }
}

fn lead(deal: &Deal, seat: Seat, cards: &[Card]) -> Action {
    if deal.points(seat) >= WINNING_POINTS {
        return Action::Declare66;
    }

    if deal.pending_marriage().is_none() {
        let marriage = deal
            .legal_actions(seat)
            .into_iter()
            .filter(|action| matches!(action, Action::Marriage(_)))
            .max_by_key(|&action| action == Action::Marriage(deal.trump()));
        if let Some(marriage) = marriage {
            return marriage;
        }
    }

    let is_trump = |card: &Card| card.suit == deal.trump();
    let card = if deal.strict() {
        cards.iter().max_by_key(|card| (card.rank, is_trump(card)))
    } else {
        cards.iter().min_by_key(|card| (is_trump(card), card.rank))
    };
    Action::Play(*card.unwrap())
}

/// Wins the trick as cheaply as possible when that is worth a card, and
/// otherwise throws the least valuable one.
fn reply(deal: &Deal, cards: &[Card], led: Card) -> Card {
    let is_trump = |card: &Card| card.suit == deal.trump();
    let cost = |card: &&Card| (is_trump(card), card.rank);

    let same_suit = cards
        .iter()
        .filter(|card| card.suit == led.suit && card.rank > led.rank)
        .max_by_key(|card| card.rank);
    let trump = cards
        .iter()
        .filter(|card| is_trump(card) && led.suit != deal.trump())
        .min_by_key(cost);
    let cheapest = cards.iter().min_by_key(cost).unwrap();

    match (same_suit, trump) {
        (Some(card), _) => *card,
        (None, Some(card)) if deal.strict() || led.rank >= Rank::Tizes => *card,
        _ => *cheapest,
    }
}
