# Blind launch

Prototype of a two-player game played on a public blueprint, an apartment floor plan. Both players see the whole plan. The defender builds defences, the attacker launches objects at the heat core, and reaching the core ends the game. Nothing about the building is hidden. Only the other player's decisions are, so the game is about anticipating them.

What exists today: one player, one apartment, attacker side only. The five object types move by physical properties alone (weight, bounce, glide), so the forecast on the page is exact.

- `sim/`: the simulation. Rust, `no_std`, whole numbers only. `KINDS` in `lib.rs` holds the object properties, `levels.rs` holds the blueprints.
- `wasm/`: a thin layer that exposes the simulation to a browser.
- `cli/`: headless matches. `cargo run --release -p cli 12000` measures how often random launches win.
- `web/index.src.html`: the page. `./build.sh` builds the workspace and the WASM, then writes `web/index.html`.

## Check that native and WASM agree

    cargo run --release -p cli --bin trace > trace.txt
    node web/check.js target/wasm32-unknown-unknown/release/blind_wasm.wasm trace.txt

## Not built yet

- Defences built by the defender, in place of the fixed apartment layout. `levels.rs` already uses the shape a built defence will have.
- Rounds where both players commit in secret, then the simulation runs. Still to decide: what happens if nobody reaches the core, and what carries over between rounds.
- A second player and the server (Axum, Tokio, WebSockets), LAN discovery, React and TypeScript. Each player's secret choices must stay on the server.
- Collisions between objects.

## Possible expansion: first-person blind run

An FPS mode where the attacker goes through the apartment from the inside, the way you would go through a maze. The run is blind: you see only what your agents see, not the blueprint view. Two versions to explore:

- Switch between agents and look through whichever one you choose.
- Control only one agent directly, such as the seeker, and use the others as recon.

This is the one place where hiding fits the game, because it hides your view rather than the building. Steering in this mode would come from the player, not from autonomous behaviour.
