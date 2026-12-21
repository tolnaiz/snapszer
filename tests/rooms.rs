use laravel::broadcast;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Creates a room as Anna and returns her cookies' response and the room code.
async fn open_room(app: &Application) -> (TestResponse, String) {
    let anna = app.post("/rooms").form([("nickname", "Anna")]).await;
    anna.assert_redirect();
    let code = anna
        .header("location")
        .unwrap()
        .trim_start_matches("/rooms/")
        .to_owned();

    (anna, code)
}

#[laravel::test]
async fn the_lobby_renders(app: Application) {
    app.get("/")
        .await
        .assert_inertia()
        .component("Lobby")
        .has("nickname")
        .has("currentRoom")
        // Tests broadcast nowhere, so the browser is told to poll instead of opening a websocket...
        .equals("reverb", Value::Null);
}

#[laravel::test]
async fn a_nickname_is_required(app: Application) {
    app.post("/rooms")
        .from("/")
        .form([("nickname", "")])
        .await
        .assert_redirect_back_with_errors(&["nickname"]);
    app.post("/rooms")
        .from("/")
        .form([("nickname", "x".repeat(21))])
        .await
        .assert_redirect_back_with_errors(&["nickname"]);
}

#[laravel::test]
async fn the_creator_waits_in_the_new_room(app: Application) {
    let (anna, code) = open_room(&app).await;
    assert_eq!(code.len(), 4);

    app.get(format!("/rooms/{code}"))
        .with_cookies_from(&anna)
        .await
        .assert_inertia()
        .component("Room")
        .equals("room.status", "waiting")
        .equals("room.you", 0)
        .equals("room.players.0.nickname", "Anna")
        .equals("game", Value::Null);

    app.get("/")
        .with_cookies_from(&anna)
        .await
        .assert_inertia()
        .equals("currentRoom", code.as_str());
}

#[laravel::test]
async fn a_second_player_joins_by_code_and_the_match_starts(app: Application) {
    let broadcasts = broadcast::fake();
    let (anna, code) = open_room(&app).await;

    let bela = app
        .post(format!("/rooms/{}/players", code.to_lowercase()))
        .form([("nickname", "Béla")])
        .await;
    bela.assert_redirect_to(format!("/rooms/{code}"));
    assert_eq!(
        broadcasts.broadcast_named("RoomUpdated")[0].channels,
        [format!("private-rooms.{code}")]
    );

    let anna_page = app.get(format!("/rooms/{code}")).with_cookies_from(&anna).await;
    let bela_page = app.get(format!("/rooms/{code}")).with_cookies_from(&bela).await;
    let anna_hand = anna_page.assert_inertia().prop("game.hand").cloned().unwrap();
    let bela_hand = bela_page.assert_inertia().prop("game.hand").cloned().unwrap();

    bela_page
        .assert_inertia()
        .equals("room.status", "playing")
        .equals("room.you", 1)
        .has_count("game.hand", 5)
        .equals("game.opponent_hand_count", 5);
    assert_ne!(anna_hand, bela_hand);
    assert!(!bela_page.text().contains(&anna_hand.to_string()));
}

#[laravel::test]
async fn a_third_visitor_cannot_take_a_seat(app: Application) {
    let (_, code) = open_room(&app).await;
    app.post(format!("/rooms/{code}/players"))
        .form([("nickname", "Béla")])
        .await;

    app.post(format!("/rooms/{code}/players"))
        .from(&format!("/rooms/{code}"))
        .form([("nickname", "Cili")])
        .await
        .assert_redirect_back_with_errors(&["code"]);
    app.get(format!("/rooms/{code}"))
        .await
        .assert_inertia()
        .equals("room.you", Value::Null)
        .equals("game", Value::Null);
}

#[laravel::test]
async fn an_unknown_code_is_rejected(app: Application) {
    app.post("/rooms/ZZZZ/players")
        .from("/")
        .form([("nickname", "Béla")])
        .await
        .assert_redirect_back_with_errors(&["code"]);
    app.get("/rooms/ZZZZ").await.assert_not_found();
}

#[laravel::test]
async fn players_take_turns(app: Application) {
    let (anna, code) = open_room(&app).await;
    let bela = app
        .post(format!("/rooms/{code}/players"))
        .form([("nickname", "Béla")])
        .await;
    let page = app.get(format!("/rooms/{code}")).with_cookies_from(&anna).await;
    let anna_leads = page.assert_inertia().prop("game.turn") == Some(&json!(0));
    let (leader, waiter) = if anna_leads { (&anna, &bela) } else { (&bela, &anna) };
    let room = format!("/rooms/{code}");

    let waiter_card = app
        .get(&room)
        .with_cookies_from(waiter)
        .await
        .assert_inertia()
        .prop("game.hand.0")
        .cloned()
        .unwrap();
    app.post(format!("{room}/moves"))
        .with_cookies_from(waiter)
        .from(&room)
        .form([
            ("kind", "play_card"),
            ("suit", waiter_card["suit"].as_str().unwrap()),
            ("rank", waiter_card["rank"].as_str().unwrap()),
        ])
        .await
        .assert_redirect_back_with_errors(&["kind"]);

    let card = app
        .get(&room)
        .with_cookies_from(leader)
        .await
        .assert_inertia()
        .prop("game.hand.0")
        .cloned()
        .unwrap();
    app.post(format!("{room}/moves"))
        .with_cookies_from(leader)
        .from(&room)
        .form([
            ("kind", "play_card"),
            ("suit", card["suit"].as_str().unwrap()),
            ("rank", card["rank"].as_str().unwrap()),
        ])
        .await
        .assert_redirect_back_without_errors();

    app.get(&room)
        .with_cookies_from(waiter)
        .await
        .assert_inertia()
        .has_count("game.trick", 1)
        .equals("game.trick.0.card", card)
        .equals("game.opponent_hand_count", 4);
}

#[laravel::test]
async fn leaving_mid_match_ends_it_for_the_opponent(app: Application) {
    let (anna, code) = open_room(&app).await;
    let bela = app
        .post(format!("/rooms/{code}/players"))
        .form([("nickname", "Béla")])
        .await;

    app.delete(format!("/rooms/{code}/players"))
        .with_cookies_from(&anna)
        .await
        .assert_redirect_to("/");

    app.get(format!("/rooms/{code}"))
        .with_cookies_from(&bela)
        .await
        .assert_inertia()
        .equals("room.status", "abandoned")
        .equals("room.players.0", Value::Null);
}

#[laravel::test]
async fn a_visitor_plays_against_the_computer(app: Application) {
    let anna = app.post("/rooms/computer").form([("nickname", "Anna")]).await;
    anna.assert_redirect();
    let room = anna.header("location").unwrap().to_owned();

    app.get(&room)
        .with_cookies_from(&anna)
        .await
        .assert_inertia()
        .equals("room.status", "playing")
        .equals("room.you", 0)
        .equals("room.players.1.is_computer", true)
        .has_count("game.hand", 5);

    let game = wait_for_turn(&app, &room, &anna).await;
    let card = &game["hand"][0];
    app.post(format!("{room}/moves"))
        .with_cookies_from(&anna)
        .from(&room)
        .form([
            ("kind", "play_card"),
            ("suit", card["suit"].as_str().unwrap()),
            ("rank", card["rank"].as_str().unwrap()),
        ])
        .await
        .assert_redirect_back_without_errors();

    let game = wait_for_turn(&app, &room, &anna).await;
    assert!(!game["last_trick"].is_null());
}

#[laravel::test]
async fn playing_the_computer_needs_a_nickname(app: Application) {
    app.post("/rooms/computer")
        .from("/")
        .form([("nickname", "")])
        .await
        .assert_redirect_back_with_errors(&["nickname"]);
}

/// Waits until the computer has moved and returns the visitor's view of the game.
async fn wait_for_turn(app: &Application, room: &str, visitor: &TestResponse) -> Value {
    for _ in 0..100 {
        let page = app.get(room).with_cookies_from(visitor).await;
        let game = page.assert_inertia().prop("game").cloned().unwrap();
        if game["turn"] != json!(1) {
            return game;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }

    panic!("the computer never moved");
}
