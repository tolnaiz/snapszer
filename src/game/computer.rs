use std::time::Duration;

use laravel::task;

use super::lobby::Lobby;
use crate::events::RoomUpdated;

const THINKING_TIME: Duration = Duration::from_millis(1200);

/// Plays the computer's moves in the background until it is the visitor's turn
/// again, pausing before each one so the visitor can follow along.
pub fn take_turns(code: String) -> laravel::Result<()> {
    task::background(async move {
        let lobby = laravel::resolve::<Lobby>().await?;

        while lobby.is_computer_on_turn(&code) {
            tokio::time::sleep(THINKING_TIME).await;
            if lobby.play_computer_move(&code).is_err() {
                break;
            }
            RoomUpdated::notify_everyone(&code).await;
        }

        Ok(())
    })
}
