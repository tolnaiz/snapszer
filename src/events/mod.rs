use laravel::event::Event;

#[derive(Event)]
pub struct ExampleEvent {
    pub id: u64,
}

/// Tells both players' tables to reload their own view of the room.
/// It carries no game data, so no hand can leak through the shared channel.
#[derive(Event)]
#[event(broadcast(private = "rooms.{code}", immediately))]
pub struct RoomUpdated {
    pub code: String,
}

impl RoomUpdated {
    /// Pushes the update to the other player. A Reverb hiccup must not fail the move itself,
    /// and Echo resyncs on reconnect anyway...
    pub async fn notify(code: &str) {
        let event = RoomUpdated { code: code.to_owned() };

        if let Err(error) = laravel::broadcast::event(event).to_others().await {
            tracing::warn!(%error, code, "could not broadcast a room update");
        }
    }
}
