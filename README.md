# POST-U-LATE

The O is drawn faint and hollow, so the name reads PST-U-LATE: pssst, you're late.


Prototype of a two-player game set in an apartment. Both players see the outer walls. The defender builds what is inside, and the attacker, a police captain, sends in drones to reach the heat core. Reaching the core ends the game. The attacker never sees the interior directly: drone sensors map whatever is in range and in line of sight, and the blueprint is reconstructed from that. Hidden information is only ever the other player's decisions.

A match runs in five steps:

1. Defence: the defender picks where the heat core sits and spends 100 points on traps: sentries (30), weak floors that hold 3 in total (8 plus 1 per 40 x 40 of area) and door traps, a door left open in a doorway plus a plate that slams it shut (25). The building's walls are fixed. A plate can't sit on a weak floor (or a floor under a plate), since the drone pressing it could only fall; a plate behind a floor is fine, and two light drones crossing one at a time can press it together. A placed sentry or weak floor must be at least 240 from every entrance (doorways, gaps and breakable windows in the street-side wall), so drones get inside before anything fires on them; the building's own sentries are exempt. Commit is blocked unless some drone could still reach the core. Then the device is passed to the attacker, or over the LAN the attacker plays from their own browser (see below). A building's own hazards (sentries, plates with their doors, weak floors) count against that budget at the same prices, so the apartment's defender has 12 to spend, the bathhouse's 75 and the bus depot's 70; breakable walls are free because they help the attacker. Buildings: the apartment, Studio 04, Two-bedroom flat, Courtyard house, Hotel wing, and from the POST-U-LATE-Arenas package Covered market, Municipal archive, Old bathhouse, Cinema 17 and Bus depot.
2. Recon: the attacker gets three recon drones and sends them in one at a time. Each has a 12-second battery and a camera that sees a 90-degree cone in the direction it moves; hovering at a waypoint pans the camera all the way round.
3. Revision: whatever each drone sees is added to the shared blueprint, and the attacker plans the next route from it. Walls are mapped in 16 stretches, so only the part a camera actually saw is drawn, and the forecast only uses those stretches. Recon drones can spot the core but can't take it.
4. Commitment: when the drones are used up or the attacker ends recon, they commit one attack plan with the strike team (breacher, runner, anchor, decoy). Every strike drone needs a route. Each run is saved before it plays, so reloading the page mid-run can't undo it.
5. Resolution: the attack plays out with no further intervention. If no strike drone reaches the core, another round starts: up to 3 rounds, with 3, 2, then 1 recon drones. The attacker's map carries over (including what the strike team saw), and so does damage: a wall broken, a floor collapsed or a plate pressed in any run stays that way for the rest of the match (a trap the defender changes between rounds starts fresh), and earlier rounds' trails stay on the copy as fainter layers. Between rounds the defender may make up to 2 changes (add, move or remove a trap; the core stays put). Traps the attacker saw in an earlier round stay on the copy, and in the forecast, as "last seen round N" in their old positions until a drone sees them again. The whole interior is revealed only when the match ends: the core reached, or the defence held for all 3 rounds. Over the LAN the server flies the strike team too, so a failed attack shows the attacker only what its drones saw.

Drones: strike drones (breacher, runner, anchor) can capture the core; support drones (decoy, EMP drone) can't. The EMP drone, and every recon drone, carries one pulse that fires by itself when a sentry comes within 230 and stops every sentry within 280 it can see from firing for 5 seconds. Drones are solid and can't share a spot. Weak floors carry the combined weight of everything on them, and capturing the core needs line of sight. A weak floor costs the defender 8 plus 1 per 40 x 40 of area. Each drone's weight is shown on its button, its team chip and on the drone itself, because weak floors hold 3 in total and plates need 3; the forecast marks where a drone would fall through, and where (and with how much weight) a plate gets pressed.

Drones walk routes the player draws, point by point, with waits and a rule for when they are blocked; they never find their own way. Physics applies on contact. The forecast only uses what has been mapped, so poor recon has consequences.

- `sim/`: the simulation. Rust, `no_std`, whole numbers only. `KINDS` in `lib.rs` holds the object properties, `levels.rs` holds the blueprints.
- `wasm/`: a thin layer that exposes the simulation to a browser.
- `cli/`: headless matches. `cargo run --release -p cli 12000` measures how often random launches win.
- `web/index.src.html`: the page. `./build.sh` builds the workspace and the WASM, then writes `web/index.html`.

## Single player

The menu next to the building list picks the opponent. **Two players** share the device as before. **Vs computer**: you attack and the computer defends with the same budget and rules. It builds many defences, flies likely attacks at each (the shortest routes in from every entrance, with different strike teams) and keeps the one that holds best. Between rounds it makes up to 2 changes, tested against the routes you actually used. A defence is only used if a cleverer attacker that knows it (routing round sentries, floors and plates, bringing EMP drones and decoys) can still win, so every match is winnable. **Challenge**: the computer's defence from a fixed seed, the same for everyone, for speedruns. Two records are kept per building in this browser: fewest drones launched (ties go to the earlier capture in game time), and fastest real time, which runs from the first touch of the plan to the capture, with the attack counted at normal speed. The building's own hazards still count against the computer's budget, so it has nothing to add in the apartment. Single player works on one device; the LAN keeps two players. Open the page with `?debug` to get test hooks on `window.PUL`.

## Level editor

"Level editor" (top right, single-device play only) designs a whole building: entrances and glass windows in the street-side wall, walls, drywall a breacher can break, fixtures (counters, beds, pillars), room names, and where the heat core starts. The top and side walls are generated. Every edit is checked with a drone-sized flood fill from the street, and an edit is refused if it would seal off any part of the building or the core. So a wall drawn from end to end can't be placed, and every room needs a doorway at least 40 wide. Drywall and windows count as open, since a breacher gets through. A building needs at least one open doorway (recon drones can't break glass) and has room for 24 pieces, shell included, so the defender always keeps room for traps. Buildings are saved in this browser and appear in the building list marked "(yours)"; Export and Import pass one around as text. LAN play offers only the built-in buildings for now.

## Look and playback

The art style is Carbon Copy: ivory paper, indigo ink, fluorescent orange for your own drones and plans, carmine for danger. The defender and the debrief see the original in crisp ink; the attacker's map is a carbon copy that prints darker where several flights saw the same thing, with ink stains where drones were destroyed. Closed doors print as stamps, plates as official seals, sentries as surveying instruments. Committing an attack stamps it, and the debrief is stamped CORE REACHED or REJECTED.

Playback (the button next to Speed): Live plays everything at once; Director slows down around consequential events (sentry fire, a drone drained, a floor giving way, a plate, an EMP, the core) with a caption; Reconstruction replays the run once per drone, showing only what that drone spotted.

## Play over a LAN

    ./build.sh
    cargo run --release -p server

The server prints its address (port 8787, or set `PORT`). Everyone who opens it lands in the lobby: the list of rooms on this host, each with its building, how far along it is and which sides are free. Take a side in a room, or create one and send the other player its invite link (`?room=CODE`). A reloaded tab returns to its room and seat; "Leave room" goes back to the lobby; rooms nobody has been connected to for 15 minutes are removed. The page is built into the server, so after pulling or rebuilding, restart the server: an old server keeps serving the old page, and a browser tab left open across an update is told to reload (build.sh stamps each build from the page and simulation sources; the server and every tab compare stamps). Both players open it in a browser on the same network and pick a side. The defence and the recon flights stay on the server: the attacker's browser only receives what its drones saw. Once the attack is committed, the whole match is revealed and both browsers play the attack out. Opening `web/index.html` directly still plays on one device.

## Check that native and WASM agree

    cargo run --release -p cli --bin trace > trace.txt
    node web/check.js target/wasm32-unknown-unknown/release/blind_wasm.wasm trace.txt

## Not built yet

- Rounds where both players commit in secret, then the simulation runs. Still to decide: what happens if nobody reaches the core, and what carries over between rounds.
- Finding the server automatically on the LAN (for now, type the printed address or share an invite link), React and TypeScript.
- Collisions between objects.

## Possible expansion: first-person blind run

An FPS mode where the attacker goes through the apartment from the inside, the way you would go through a maze. The run is blind: you see only what your agents see, not the blueprint view. Two versions to explore:

- Switch between agents and look through whichever one you choose.
- Control only one agent directly, such as the seeker, and use the others as recon.

This is the one place where hiding fits the game, because it hides your view rather than the building. Steering in this mode would come from the player, not from autonomous behaviour.
