# snapszer-engine

Pure Rust rules engine (workspace crate, used by the app as `snapszer_engine`) for Snapszer (Hungarian Schnapsen), 1v1. No I/O, no
networking and no web framework: the backend owns a `Match`, applies each
player's `Action`, and sends every player `match.view(seat)` (a serde
`PlayerView` with their hand, the table and their `legal_actions`).

```rust
use snapszer_engine::*;
let mut m = Match::new(DEFAULT_TARGET, Seat::B, seed_from_os_rng);
m.apply(Seat::A, Action::Play(card))?;          // Ok(Some(DealResult)) when a deal ends
if m.deal().is_over() && m.winner().is_none() { m.next_deal(new_seed)?; }
```

## Rules implemented

- 20-card Hungarian pack: Ász 11, Tízes 10, Király 4, Felső 3, Alsó 2 (120 total).
- Deal 3-3, trump card face up, 2-2; 9-card talon. The non-dealer leads first.
- Open talon: any card may be played; trick won by higher card of the led
  suit or by a trump. Winner draws first; the loser of the last draw takes
  the trump card.
- Closed or exhausted talon: no drawing; must follow suit, must beat if
  possible, must trump if void.
- Marriages (Király + Felső): 20, or 40 in trumps. Only the player on lead
  announces, then must lead one of the two cards or claim 66. Points count
  only once the player has taken a trick.
- Trump Alsó exchange for the face-up trump card.
- Closing the talon by the player on lead.
- Claiming 66 ends the deal. Winner scores 3 if the loser took no trick, 2 if
  the loser has under 33 points, else 1.
- Match to 7 game points, dealer alternates.

## Computer player

`bot::choose_action(deal, seat, seed)` picks a move for `seat`. It shuffles the
cards that seat can't see, plays every legal move out on many such deals and
takes the one that wins the most game points on average. It never uses the
opponent's real hand or the talon order.

## Rule guesses (marked `RULE GUESS` in the code)

1. Trump Alsó exchange: only on lead, talon open, at least one face-down card
   left under the trump. No trick needs to have been won first.
2. Closing is allowed before the first trick too, while the trump card is
   still under the talon.
3. Closer fails to reach 66: opponent scores 2, or 3 if the opponent had no
   trick when the talon was closed. If the opponent reaches 66 instead they
   get the larger of this and the normal score.
4. False 66 claim: opponent scores 2, or 3 if the opponent has no trick yet.
5. Reaching 66 with the very last trick counts as a claim.
6. Talon played out without a claim: last trick wins, scored on the usual
   1/2/3 scale.
7. Match target 7 game points; the deal alternates.
8. A player's view shows their own points but not the opponent's.

Not implemented: extra Hungarian announcements (e.g. "snapszer" bids,
doubling), and the 3-player variant.
