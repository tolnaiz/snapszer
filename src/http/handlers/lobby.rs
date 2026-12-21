use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::game::lobby::Lobby;
use crate::game::player;

pub async fn show(lobby: Inject<Lobby>, session: Session) -> Page {
    let player_id = player::player_id(&session);

    inertia::render(
        "Lobby",
        props! {
            nickname => player::nickname(&session),
            currentRoom => lobby.current_room(&player_id),
        },
    )
}
