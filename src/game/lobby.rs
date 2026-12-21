use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use laravel::container::singleton;
use rand::Rng;
use serde::Serialize;

use super::engine::{self, Action, Game, PlayerView, Seat};

const CODE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ";
const CODE_LENGTH: usize = 4;
const COMPUTER_NICKNAME: &str = "Computer";
// GUESS: a room nobody has touched for two hours is abandoned...
const IDLE_ROOM_TTL: Duration = Duration::from_secs(2 * 60 * 60);

/// Every open room, kept in memory by the web process.
#[derive(Default)]
pub struct Lobby {
    rooms: Mutex<HashMap<String, Room>>,
}

#[singleton]
async fn lobby() -> laravel::Result<Lobby> {
    Ok(Lobby::default())
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum LobbyError {
    #[error("There is no room with that code.")]
    RoomNotFound,
    #[error("This room already has two players.")]
    RoomFull,
    #[error("You are not seated in this room.")]
    NotSeated,
    #[error("The match in this room is not running.")]
    NotPlaying,
    #[error("{0}")]
    IllegalMove(String),
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RoomStatus {
    Waiting,
    Playing,
    Abandoned,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct PlayerInfo {
    pub nickname: String,
    pub is_computer: bool,
}

/// What one visitor of a room may see. `game` only holds their own hand.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct RoomView {
    pub code: String,
    pub status: RoomStatus,
    pub you: Option<Seat>,
    pub players: [Option<PlayerInfo>; 2],
}

struct Player {
    /// The visitor in this seat, or `None` for the computer.
    id: Option<String>,
    nickname: String,
}

impl Player {
    fn visitor(id: &str, nickname: &str) -> Self {
        Player {
            id: Some(id.into()),
            nickname: nickname.into(),
        }
    }

    fn computer() -> Self {
        Player {
            id: None,
            nickname: COMPUTER_NICKNAME.into(),
        }
    }

    fn is_computer(&self) -> bool {
        self.id.is_none()
    }
}

struct Room {
    players: [Option<Player>; 2],
    status: RoomStatus,
    game: Option<Box<dyn Game>>,
    touched_at: Instant,
}

impl Room {
    fn hosted_by(player_id: &str, nickname: &str) -> Self {
        Room {
            players: [Some(Player::visitor(player_id, nickname)), None],
            status: RoomStatus::Waiting,
            game: None,
            touched_at: Instant::now(),
        }
    }

    fn start_match(&mut self) {
        self.status = RoomStatus::Playing;
        self.game = Some(engine::new_match());
    }

    fn seat_of(&self, player_id: &str) -> Option<Seat> {
        (0..2).find(|&seat| {
            self.players[seat]
                .as_ref()
                .is_some_and(|p| p.id.as_deref() == Some(player_id))
        })
    }

    /// The computer's seat, if it is its turn.
    fn computer_on_turn(&self) -> Option<Seat> {
        let seat = (0..2).find(|&seat| self.players[seat].as_ref().is_some_and(Player::is_computer))?;
        let turn = self.game.as_ref()?.view(seat).turn;

        (self.status == RoomStatus::Playing && turn == Some(seat)).then_some(seat)
    }

    /// Nobody is left to play, not counting the computer.
    fn is_empty(&self) -> bool {
        self.players.iter().flatten().all(Player::is_computer)
    }
}

pub fn normalize_code(code: &str) -> String {
    code.trim().to_ascii_uppercase()
}

impl Lobby {
    /// Opens a room with the player in seat 0, leaving any room they were in.
    pub fn create(&self, player_id: &str, nickname: &str) -> String {
        self.open(player_id, Room::hosted_by(player_id, nickname))
    }

    /// Opens a room with the computer in seat 1 and starts the match.
    pub fn create_against_computer(&self, player_id: &str, nickname: &str) -> String {
        let mut room = Room::hosted_by(player_id, nickname);
        room.players[1] = Some(Player::computer());
        room.start_match();

        self.open(player_id, room)
    }

    fn open(&self, player_id: &str, room: Room) -> String {
        let mut rooms = self.rooms.lock().unwrap();
        rooms.retain(|_, room| room.touched_at.elapsed() < IDLE_ROOM_TTL);
        leave_all(&mut rooms, player_id);

        let code = fresh_code(&rooms);
        rooms.insert(code.clone(), room);

        code
    }

    /// Seats the player; joining a room you already sit in just updates the nickname.
    pub fn join(&self, code: &str, player_id: &str, nickname: &str) -> Result<Seat, LobbyError> {
        let mut rooms = self.rooms.lock().unwrap();
        let code = normalize_code(code);
        let room = rooms.get_mut(&code).ok_or(LobbyError::RoomNotFound)?;

        if let Some(seat) = room.seat_of(player_id) {
            room.players[seat].as_mut().unwrap().nickname = nickname.into();
            return Ok(seat);
        }
        if room.status != RoomStatus::Waiting {
            return Err(LobbyError::RoomFull);
        }
        let seat = (0..2)
            .find(|&seat| room.players[seat].is_none())
            .ok_or(LobbyError::RoomFull)?;

        room.players[seat] = Some(Player::visitor(player_id, nickname));
        room.touched_at = Instant::now();
        if room.players.iter().all(Option::is_some) {
            room.start_match();
        }
        leave_all_except(&mut rooms, player_id, &code);

        Ok(seat)
    }

    /// Leaving the waiting room frees the seat; leaving a running match ends it.
    pub fn leave(&self, code: &str, player_id: &str) -> Result<(), LobbyError> {
        let mut rooms = self.rooms.lock().unwrap();
        let code = normalize_code(code);
        let room = rooms.get_mut(&code).ok_or(LobbyError::RoomNotFound)?;
        let seat = room.seat_of(player_id).ok_or(LobbyError::NotSeated)?;

        room.players[seat] = None;
        room.touched_at = Instant::now();
        if room.status == RoomStatus::Playing {
            room.status = RoomStatus::Abandoned;
        }
        if room.is_empty() {
            rooms.remove(&code);
        }

        Ok(())
    }

    pub fn play(&self, code: &str, player_id: &str, action: Action) -> Result<(), LobbyError> {
        let mut rooms = self.rooms.lock().unwrap();
        let room = rooms.get_mut(&normalize_code(code)).ok_or(LobbyError::RoomNotFound)?;
        let seat = room.seat_of(player_id).ok_or(LobbyError::NotSeated)?;

        if room.status != RoomStatus::Playing {
            return Err(LobbyError::NotPlaying);
        }
        let game = room.game.as_mut().ok_or(LobbyError::NotPlaying)?;
        game.apply(seat, action).map_err(LobbyError::IllegalMove)?;
        room.touched_at = Instant::now();

        Ok(())
    }

    pub fn is_computer_on_turn(&self, code: &str) -> bool {
        let rooms = self.rooms.lock().unwrap();

        rooms
            .get(&normalize_code(code))
            .is_some_and(|room| room.computer_on_turn().is_some())
    }

    /// Makes one move for the computer, if it is still its turn.
    pub fn play_computer_move(&self, code: &str) -> Result<(), LobbyError> {
        let mut rooms = self.rooms.lock().unwrap();
        let room = rooms.get_mut(&normalize_code(code)).ok_or(LobbyError::RoomNotFound)?;
        let seat = room.computer_on_turn().ok_or(LobbyError::NotPlaying)?;
        let game = room.game.as_mut().ok_or(LobbyError::NotPlaying)?;

        game.play_for_computer(seat).map_err(LobbyError::IllegalMove)
    }

    pub fn room(&self, code: &str, player_id: &str) -> Option<RoomView> {
        let rooms = self.rooms.lock().unwrap();
        let code = normalize_code(code);
        let room = rooms.get(&code)?;

        Some(RoomView {
            code,
            status: room.status,
            you: room.seat_of(player_id),
            players: [0, 1].map(|seat| {
                room.players[seat].as_ref().map(|p| PlayerInfo {
                    nickname: p.nickname.clone(),
                    is_computer: p.is_computer(),
                })
            }),
        })
    }

    /// The match as the player sees it, or `None` for anyone not seated.
    pub fn game(&self, code: &str, player_id: &str) -> Option<PlayerView> {
        let rooms = self.rooms.lock().unwrap();
        let room = rooms.get(&normalize_code(code))?;
        let seat = room.seat_of(player_id)?;

        room.game.as_ref().map(|game| game.view(seat))
    }

    /// The room the player sits in, if it is still waiting or playing.
    pub fn current_room(&self, player_id: &str) -> Option<String> {
        let rooms = self.rooms.lock().unwrap();
        rooms
            .iter()
            .find(|(_, room)| room.status != RoomStatus::Abandoned && room.seat_of(player_id).is_some())
            .map(|(code, _)| code.clone())
    }
}

fn fresh_code(rooms: &HashMap<String, Room>) -> String {
    let mut rng = rand::rng();
    loop {
        let code: String = (0..CODE_LENGTH)
            .map(|_| CODE_ALPHABET[rng.random_range(0..CODE_ALPHABET.len())] as char)
            .collect();
        if !rooms.contains_key(&code) {
            return code;
        }
    }
}

fn leave_all(rooms: &mut HashMap<String, Room>, player_id: &str) {
    leave_all_except(rooms, player_id, "");
}

// A player sits in one room at a time, so opening or joining another one leaves the rest...
fn leave_all_except(rooms: &mut HashMap<String, Room>, player_id: &str, keep: &str) {
    for (code, room) in rooms.iter_mut() {
        if code == keep {
            continue;
        }
        if let Some(seat) = room.seat_of(player_id) {
            room.players[seat] = None;
            if room.status == RoomStatus::Playing {
                room.status = RoomStatus::Abandoned;
            }
        }
    }
    rooms.retain(|_, room| !room.is_empty());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lobby_with_match() -> (Lobby, String) {
        let lobby = Lobby::default();
        let code = lobby.create("anna", "Anna");
        lobby.join(&code, "bela", "Béla").unwrap();
        (lobby, code)
    }

    #[test]
    fn the_second_player_starts_the_match() {
        let lobby = Lobby::default();
        let code = lobby.create("anna", "Anna");
        assert_eq!(lobby.room(&code, "anna").unwrap().status, RoomStatus::Waiting);
        assert!(lobby.game(&code, "anna").is_none());

        assert_eq!(lobby.join(&code.to_lowercase(), "bela", "Béla"), Ok(1));

        let room = lobby.room(&code, "bela").unwrap();
        assert_eq!(room.status, RoomStatus::Playing);
        assert_eq!(room.you, Some(1));
        assert_eq!(room.players[0].as_ref().unwrap().nickname, "Anna");
    }

    #[test]
    fn each_player_sees_only_their_own_hand() {
        let (lobby, code) = lobby_with_match();
        let anna = lobby.game(&code, "anna").unwrap();
        let bela = lobby.game(&code, "bela").unwrap();

        assert_eq!(anna.hand.len(), 5);
        assert_eq!(anna.opponent_hand_count, 5);
        assert!(anna.hand.iter().all(|card| !bela.hand.contains(card)));
        assert!(lobby.game(&code, "stranger").is_none());
        assert_eq!(lobby.room(&code, "stranger").unwrap().you, None);
    }

    #[test]
    fn a_full_room_turns_away_a_third_player() {
        let (lobby, code) = lobby_with_match();

        assert_eq!(lobby.join(&code, "cili", "Cili"), Err(LobbyError::RoomFull));
        assert_eq!(lobby.join("ZZZZ", "cili", "Cili"), Err(LobbyError::RoomNotFound));
    }

    #[test]
    fn rejoining_keeps_the_seat_and_hand() {
        let (lobby, code) = lobby_with_match();
        let hand = lobby.game(&code, "anna").unwrap().hand;

        assert_eq!(lobby.join(&code, "anna", "Anna"), Ok(0));
        assert_eq!(lobby.game(&code, "anna").unwrap().hand, hand);
    }

    #[test]
    fn only_the_player_on_turn_may_move() {
        let (lobby, code) = lobby_with_match();
        let anna = lobby.game(&code, "anna").unwrap();
        let (mover, waiter) = if anna.turn == Some(0) {
            ("anna", "bela")
        } else {
            ("bela", "anna")
        };
        let card = lobby.game(&code, waiter).unwrap().hand[0];

        assert!(matches!(
            lobby.play(&code, waiter, Action::Play(card)),
            Err(LobbyError::IllegalMove(_))
        ));
        assert_eq!(
            lobby.play(&code, "stranger", Action::CloseTalon),
            Err(LobbyError::NotSeated)
        );

        let card = lobby.game(&code, mover).unwrap().hand[0];
        lobby.play(&code, mover, Action::Play(card)).unwrap();
        assert_eq!(lobby.game(&code, waiter).unwrap().trick.len(), 1);
    }

    #[test]
    fn leaving_a_running_match_abandons_it() {
        let (lobby, code) = lobby_with_match();
        lobby.leave(&code, "anna").unwrap();

        let room = lobby.room(&code, "bela").unwrap();
        assert_eq!(room.status, RoomStatus::Abandoned);
        assert!(room.players[0].is_none());
        assert_eq!(
            lobby.play(&code, "bela", Action::CloseTalon),
            Err(LobbyError::NotPlaying)
        );
    }

    #[test]
    fn leaving_the_waiting_room_closes_it() {
        let lobby = Lobby::default();
        let code = lobby.create("anna", "Anna");
        lobby.leave(&code, "anna").unwrap();

        assert!(lobby.room(&code, "anna").is_none());
    }

    #[test]
    fn the_computer_plays_a_whole_deal() {
        let lobby = Lobby::default();
        let code = lobby.create_against_computer("anna", "Anna");
        let room = lobby.room(&code, "anna").unwrap();
        assert_eq!(room.status, RoomStatus::Playing);
        assert!(room.players[1].as_ref().unwrap().is_computer);

        loop {
            let game = lobby.game(&code, "anna").unwrap();
            match game.turn {
                None => break,
                Some(0) => {
                    assert!(!lobby.is_computer_on_turn(&code));
                    lobby.play(&code, "anna", Action::Play(game.legal_cards[0])).unwrap();
                }
                Some(_) => {
                    assert!(lobby.is_computer_on_turn(&code));
                    lobby.play_computer_move(&code).unwrap();
                }
            }
        }

        assert_eq!(lobby.play_computer_move(&code), Err(LobbyError::NotPlaying));
    }

    #[test]
    fn leaving_the_computer_closes_the_room() {
        let lobby = Lobby::default();
        let code = lobby.create_against_computer("anna", "Anna");
        assert_eq!(lobby.join(&code, "bela", "Béla"), Err(LobbyError::RoomFull));

        lobby.leave(&code, "anna").unwrap();

        assert!(lobby.room(&code, "anna").is_none());
    }

    #[test]
    fn opening_a_new_room_leaves_the_old_one() {
        let (lobby, first) = lobby_with_match();
        let second = lobby.create("anna", "Anna");

        assert_eq!(lobby.current_room("anna"), Some(second));
        assert_eq!(lobby.room(&first, "bela").unwrap().status, RoomStatus::Abandoned);
    }
}
