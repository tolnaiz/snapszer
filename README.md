# Snapszer

Two-player online [Snapszer](https://hu.wikipedia.org/wiki/Snapszer) (Hungarian Schnapsen). No login: pick a nickname, create a room and send the code to your opponent.

Built with [Laravel for Rust](https://laravel.com/rust/docs) (`laravel-rust` 0.4, on axum + tokio) and its Inertia + React + TypeScript + Tailwind frontend. Realtime updates go through Laravel's broadcasting to the built-in Reverb websocket server, and the browser listens with Laravel Echo.

This repo started from the official starter (`laravel new --rust`, i.e. [laravel/rust](https://github.com/laravel/rust)). Changes from the starter:

- SQLite instead of PostgreSQL, so there is no database server to run
- The `reverb` feature is on, `.env.example` broadcasts to Reverb with local credentials, and Echo is configured in `resources/js/app.tsx`
- `npm run dev` also starts Reverb

## Requirements

- Rust 1.99 or newer (`rustup update`)
- Node.js 22.18+ or 24.11+
- Optional: the Laravel CLI (`curl -fsSL https://laravel.com/install.sh | sh`). Without it, run app commands with `cargo run -- <command>`.

## First run

```bash
npm install
laravel key:generate        # or: cargo run -- key:generate   (creates .env from .env.example)
laravel migrate             # or: cargo run -- migrate        (creates storage/app/database.sqlite)
```

## Develop

```bash
npm run dev
```

That runs four processes together and restarts the Rust ones when `src/`, `Cargo.toml` or `.env` change:

| Process | What                                   | Address                   |
| ------- | -------------------------------------- | ------------------------- |
| server  | the app (`cargo run`)                  | http://127.0.0.1:8000     |
| queue   | queue worker (broadcasts go through it)| n/a                       |
| vite    | frontend with hot reload               | proxied through the app   |
| reverb  | websocket server (`reverb:start`)      | ws://localhost:8080       |

Open http://127.0.0.1:8000.

`laravel dev` also works. It starts server, queue and Vite, so run `laravel reverb:start` next to it.

## Checks

```bash
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
npm run types:check
npm run check
npm run build
```

## Layout

See [AGENTS.md](AGENTS.md) for the full map. The parts you touch most often:

- `src/routes/web.rs`: pages, and `src/routes/channels.rs`: who may subscribe to which broadcast channel
- `src/http/handlers/`: request handlers
- `src/events/`: events, which broadcast to the browser when they're marked with `#[event(broadcast(...))]`
- `resources/js/pages/`: Inertia React pages

## How a game works

No accounts. The first visit puts a random player id in the session cookie; your nickname is stored next to it. That cookie is your seat, so reloading the page, losing the connection or coming back later puts you back at the same table.

Rooms live in memory in the web process (`src/game/lobby.rs`), keyed by a 4-letter code. Restarting the server ends all games.

### Routes

| Request | What it does |
| --- | --- |
| `GET /` | Lobby: nickname, create a room, join by code |
| `POST /rooms` `{nickname}` | Create a room, take seat 0, redirect to it |
| `POST /rooms/computer` `{nickname}` | Create a room with the computer in the other seat and start the match |
| `GET /rooms/{code}` | The room. This URL is the invite link. Props: `room` (status, your seat, nicknames) and `game` (your view only) |
| `POST /rooms/{code}/players` `{nickname}` | Take the free seat. The second player starts the match |
| `DELETE /rooms/{code}/players` | Leave. In the waiting room this frees the seat; mid-match it ends the match for both |
| `POST /rooms/{code}/moves` `{kind, suit?, rank?}` | `kind` is `play_card`, `announce` (marriage, leading its king or queen), `close_talon`, `exchange_trump_jack` or `next_deal` |

### Realtime

- After every change the server broadcasts `RoomUpdated` on `private-rooms.{code}`. The event carries only the room code. The `room` and `game` props are Inertia live props, so each browser reloads them from the server and gets only its own hand.
- `presence-tables.{code}` lists who is at the table, which drives the opponent's online dot.
- Moves are plain HTTP requests, so they work even while the websocket is reconnecting; the page reloads its view when the connection comes back.

### Playing against the computer

The computer sits in seat 1 of a normal room. After each of your moves `src/game/computer.rs` plays its turns in the background, with a short pause before each one so you can follow. It picks moves with `snapszer_engine::bot`, which never looks at your hand or the talon. The page also polls while the computer is on turn, so this mode works without a websocket server.

### The rules engine

The room layer only talks to `Game` in `src/game/engine/mod.rs` (`view(seat)` and `apply(seat, action)`). `src/game/engine/simple.rs` is a placeholder implementation, good enough to play, until the real rules engine replaces it in `engine::new_match()`.

