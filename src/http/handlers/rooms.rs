use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::events::RoomUpdated;
use crate::game::lobby::{Lobby, normalize_code};
use crate::game::player;

#[laravel::input]
#[validate(anyone)]
pub struct Nickname {
    #[validate(required, max_length(20))]
    pub nickname: String,
}

pub async fn store(lobby: Inject<Lobby>, session: Session, Valid(input): Valid<Nickname>) -> Redirect {
    let player_id = player::player_id(&session);
    player::remember_nickname(&session, &input.nickname);

    let code = lobby.create(&player_id, &input.nickname);

    Redirect::to(format!("/rooms/{code}"))
}

pub async fn show(lobby: Inject<Lobby>, session: Session, Params(code): Params<String>) -> laravel::Result<Page> {
    let player_id = player::player_id(&session);
    let code = normalize_code(&code);
    let room = lobby.room(&code, &player_id).ok_or_else(|| laravel::abort(404))?;
    let game = lobby.game(&code, &player_id);
    let updated = RoomUpdated { code: code.clone() };

    Ok(inertia::render(
        "Room",
        props! {
            nickname => player::nickname(&session),
            room => inertia::live(room, inertia::on(&updated)?),
            game => inertia::live(game, inertia::on(&updated)?),
        },
    ))
}
