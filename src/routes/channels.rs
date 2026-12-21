use laravel::broadcast::{Channels, Member};
use laravel::prelude::*;
use serde_json::json;

use crate::game::lobby::Lobby;
use crate::game::player;

pub fn routes(channel: &mut Channels) {
    channel.private("rooms.{code}", room);
    channel.presence("tables.{code}", table);
}

// The update event carries no game data, so anyone looking at the room may hear about changes,
// including a visitor who is about to take the free seat...
async fn room(Params(code): Params<String>, lobby: Inject<Lobby>, session: Session) -> bool {
    lobby.room(&code, &player::player_id(&session)).is_some()
}

/// Who is at the table right now, so each side can show whether the other is online.
async fn table(
    Params(code): Params<String>,
    lobby: Inject<Lobby>,
    session: Session,
) -> laravel::Result<Option<Member>> {
    let player_id = player::player_id(&session);
    let Some(seat) = lobby.room(&code, &player_id).and_then(|room| room.you) else {
        return Ok(None);
    };

    Ok(Some(Member::new(seat.to_string(), json!({ "seat": seat }))?))
}
