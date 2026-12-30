# Blind launch

First prototype of the hidden problem game. One player, three hidden fields, five property-driven object types.

- `sim/`: the simulation. Rust, `no_std`, whole numbers only. `KINDS` in `lib.rs` holds the object properties, `levels.rs` holds the fields.
- `wasm/`: a thin layer that exposes the simulation to a browser.
- `cli/`: headless matches. `cargo run --release -p cli 12000` measures how often random launches win.
- `web/index.src.html`: the page. `./build.sh` embeds the WASM and writes `web/index.html`.

`respond()` in `sim/src/lib.rs` is the only place where behaviour is decided. Instructions can plug in there later.

## Check that native and WASM agree

    cargo run --release -p cli --bin trace > trace.txt
    node web/check.js target/wasm32-unknown-unknown/release/blind_wasm.wasm trace.txt

## Not built yet

The server (Axum, Tokio, WebSockets), LAN discovery, React and TypeScript, and a second player.
The page also contains the hidden field inside its WASM. With a second player, that data must stay on the server.
