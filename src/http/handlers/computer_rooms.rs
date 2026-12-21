use laravel::prelude::*;

use crate::game::computer;
use crate::game::lobby::Lobby;
use crate::game::player;
use crate::http::handlers::rooms::Nickname;

pub async fn store(lobby: Inject<Lobby>, session: Session, Valid(input): Valid<Nickname>) -> laravel::Result<Redirect> {
    let player_id = player::player_id(&session);
    player::remember_nickname(&session, &input.nickname);

    let code = lobby.create_against_computer(&player_id, &input.nickname);
    computer::take_turns(code.clone())?;

    Ok(Redirect::to(format!("/rooms/{code}")))
}
