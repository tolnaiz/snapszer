use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::events::RoomUpdated;
use crate::game::computer;
use crate::game::engine::{Action, Card};
use crate::game::lobby::{Lobby, normalize_code};
use crate::game::player;

#[laravel::input]
#[validate(anyone)]
pub struct Move {
    #[validate(required, one_of(["play_card", "announce", "close_talon", "exchange_trump_jack", "declare_66", "next_deal"]))]
    pub kind: String,
    pub suit: Option<String>,
    pub rank: Option<String>,
}

pub async fn store(
    lobby: Inject<Lobby>,
    session: Session,
    Params(code): Params<String>,
    Valid(input): Valid<Move>,
) -> laravel::Result<Redirect> {
    let player_id = player::player_id(&session);
    let code = normalize_code(&code);

    let Some(action) = action(&input) else {
        invalid!(card => "Pick a card to play.");
    };
    if let Err(error) = lobby.play(&code, &player_id, action) {
        invalid!(kind => error.to_string());
    }
    RoomUpdated::notify(&code).await;
    computer::take_turns(code)?;

    Ok(Redirect::back())
}

fn action(input: &Move) -> Option<Action> {
    let card = || serde_json::from_value::<Card>(json!({ "suit": input.suit, "rank": input.rank })).ok();

    match input.kind.as_str() {
        "play_card" => card().map(Action::Play),
        "announce" => card().map(Action::Announce),
        "close_talon" => Some(Action::CloseTalon),
        "exchange_trump_jack" => Some(Action::ExchangeTrumpJack),
        "declare_66" => Some(Action::Declare66),
        "next_deal" => Some(Action::NextDeal),
        _ => None,
    }
}
