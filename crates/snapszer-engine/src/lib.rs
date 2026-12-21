//! Snapszer (Hungarian Schnapsen) rules engine.
//!
//! Pure game logic with no I/O: the server owns a [`Match`], feeds it
//! [`Action`]s from players and sends each player its [`PlayerView`].
//!
//! Rules that vary between tables are marked `RULE GUESS` in the source and
//! listed in `README.md`.

pub mod bot;
pub mod card;
pub mod deal;
pub mod game;

pub use card::{Card, Rank, Suit, full_deck, shuffled_deck};
pub use deal::{Action, Closure, Deal, DealResult, EndReason, RuleError, Seat, Trick};
pub use game::{DEFAULT_TARGET, Match, MatchError, PlayerView};
