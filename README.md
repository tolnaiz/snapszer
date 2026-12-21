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

## Status

This is just the starter so far. The lobby, rooms and game rules haven't been built yet.
