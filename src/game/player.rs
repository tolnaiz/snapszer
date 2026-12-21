use laravel::prelude::*;
use rand::Rng;

/// Visitors have no account: a random id in their session cookie is their identity.
pub fn player_id(session: &Session) -> String {
    if let Some(id) = session.get::<String>("player.id") {
        return id;
    }

    let id: String = (0..32)
        .map(|_| format!("{:x}", rand::rng().random_range(0..16u8)))
        .collect();
    session.put("player.id", &id);

    id
}

pub fn nickname(session: &Session) -> Option<String> {
    session.get("player.nickname")
}

pub fn remember_nickname(session: &Session, nickname: &str) {
    session.put("player.nickname", nickname);
}
