use laravel::prelude::*;
use laravel::validation::invalid;

use crate::events::RoomUpdated;
use crate::game::lobby::{Lobby, normalize_code};
use crate::game::player;
use crate::http::handlers::rooms::Nickname;

pub async fn store(
    lobby: Inject<Lobby>,
    session: Session,
    Params(code): Params<String>,
    Valid(input): Valid<Nickname>,
) -> laravel::Result<Redirect> {
    let player_id = player::player_id(&session);
    let code = normalize_code(&code);
    player::remember_nickname(&session, &input.nickname);

    if let Err(error) = lobby.join(&code, &player_id, &input.nickname) {
        invalid!(code => error.to_string());
    }
    RoomUpdated::notify(&code).await;

    Ok(Redirect::to(format!("/rooms/{code}")))
}

pub async fn destroy(lobby: Inject<Lobby>, session: Session, Params(code): Params<String>) -> Redirect {
    let player_id = player::player_id(&session);
    let code = normalize_code(&code);

    if lobby.leave(&code, &player_id).is_ok() {
        RoomUpdated::notify(&code).await;
    }

    Redirect::to("/")
}
