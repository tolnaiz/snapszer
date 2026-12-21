use laravel::prelude::*;

use crate::http::handlers::{computer_rooms, lobby, room_moves, room_players, rooms};

pub fn routes(route: &mut Router) {
    route.get("/", lobby::show);
    route.post("/rooms", rooms::store);
    route.post("/rooms/computer", computer_rooms::store);
    route.get("/rooms/{code}", rooms::show);
    route.post("/rooms/{code}/players", room_players::store);
    route.delete("/rooms/{code}/players", room_players::destroy);
    route.post("/rooms/{code}/moves", room_moves::store);

    route.fallback(async || laravel::abort(404));
}
