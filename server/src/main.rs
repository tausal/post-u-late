//! LAN server: hosts one match for two players on the same network.
//!
//! The defence lives only here, and recon flights are simulated here, so the attacker's browser
//! only ever receives what its drones saw. Once the attack is committed nothing can change it,
//! so the whole match is revealed to both players and each browser plays the attack out locally
//! with the same deterministic simulation.
//!
//! Run from the repository root after `./build.sh`: `cargo run --release -p server` (port 8787,
//! or set PORT). Both players open the printed address in a browser on the same network.
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::{Html, IntoResponse};
use axum::routing::get;
use axum::Router;
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sim::{levels, Blocked, Piece, PieceKind, Sim, MAPPED, MAX_OBJ, ONE, SEGS};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc::{unbounded_channel, UnboundedSender};

const RECON: usize = 3;
/// The recon drone's kind in `sim::KINDS`; strike drones are every other kind.
const RECON_KIND: usize = 1;
const BUDGET: i64 = 100;

/// One drone as the page describes it: kind, entry x, release (tenths of a second),
/// rule when blocked, and route points [x, y, wait in tenths].
#[derive(Deserialize, Serialize, Clone)]
struct Drone { k: usize, x: i64, t: u32, r: i32, route: Vec<[i64; 3]> }

#[derive(Deserialize, Serialize, Clone)]
struct Trap {
    t: String, x: i64, y: i64,
    #[serde(default)] w: i64,
    #[serde(default)] h: i64,
    #[serde(default)] px: Option<i64>,
    #[serde(default)] py: Option<i64>,
}

#[derive(Deserialize, Serialize, Clone)]
struct Defence { core: Option<[i64; 2]>, traps: Vec<Trap> }

#[derive(Clone, Copy, PartialEq, Default)]
enum Phase { #[default] Defend, Recon, Attack, Done }
impl Phase {
    fn name(self) -> &'static str {
        match self { Phase::Defend => "defend", Phase::Recon => "recon", Phase::Attack => "attack", Phase::Done => "done" }
    }
}

#[derive(Default)]
struct Match {
    level: usize,
    phase: Phase,
    defence: Option<Defence>,
    recon: Vec<Drone>,
    /// What each recon flight showed the attacker, kept so a reconnecting attacker gets it back.
    runs: Vec<Value>,
    strike: Vec<Drone>,
    /// Per piece, the wall stretches the attacker has mapped so far.
    seen: [u32; MAPPED],
    /// The attacker's map when the attack was committed, for the debrief.
    scouted: [u32; MAPPED],
}

struct Seat { token: String, tx: Option<UnboundedSender<String>> }

/// Seat 0 is the defender, seat 1 the attacker.
#[derive(Default)]
struct Room { m: Match, seats: [Option<Seat>; 2], addrs: Vec<String> }

type Shared = Arc<Mutex<Room>>;

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8787);
    let addrs = lan_addresses(port);
    let mut room = Room { addrs: addrs.clone(), ..Room::default() };
    room.m = fresh(0);
    let app = Router::new().route("/", get(page)).route("/ws", get(socket)).with_state(Arc::new(Mutex::new(room)));
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await.expect("port in use? set PORT to another one");
    println!("POST-U-LATE LAN server. Open one of these in a browser on the same network:");
    for a in &addrs { println!("  {a}"); }
    axum::serve(listener, app).await.expect("server stopped");
}

/// The game page, marked as served by this server so it plays over the network.
async fn page() -> impl IntoResponse {
    let html = page_path().and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_else(|| "<p>web/index.html not found. Run ./build.sh, then start the server from the repository root.</p>".into());
    Html(html.replacen("<head>", "<head><script>window.LAN=true</script>", 1))
}
fn page_path() -> Option<std::path::PathBuf> {
    let here = std::path::PathBuf::from("web/index.html");
    if here.exists() { return Some(here); }
    // target/release/server -> repository root
    let exe = std::env::current_exe().ok()?;
    let p = exe.parent()?.parent()?.parent()?.join("web/index.html");
    p.exists().then_some(p)
}

/// Addresses other devices can use: this machine's LAN address (found without sending anything) and localhost.
fn lan_addresses(port: u16) -> Vec<String> {
    let mut out = vec![];
    if let Ok(s) = std::net::UdpSocket::bind("0.0.0.0:0") {
        if s.connect("10.255.255.255:1").is_ok() {
            if let Ok(a) = s.local_addr() { if !a.ip().is_loopback() { out.push(format!("http://{}:{port}/", a.ip())); } }
        }
    }
    out.push(format!("http://localhost:{port}/"));
    out
}

async fn socket(ws: WebSocketUpgrade, State(room): State<Shared>) -> impl IntoResponse {
    ws.on_upgrade(move |s| client(s, room))
}

/// One browser. It first sees the lobby, then takes a seat with a token so it can come back after a drop.
async fn client(socket: WebSocket, room: Shared) {
    let (mut sink, mut stream) = socket.split();
    let (tx, mut rx) = unbounded_channel::<String>();
    let writer = tokio::spawn(async move {
        while let Some(text) = rx.recv().await { if sink.send(Message::Text(text.into())).await.is_err() { break; } }
    });
    let _ = tx.send(lobby(&room.lock().unwrap()).to_string());
    let mut seat: Option<usize> = None;
    while let Some(Ok(msg)) = stream.next().await {
        let Message::Text(text) = msg else { continue };
        let Ok(v) = serde_json::from_str::<Value>(&text) else { continue };
        let mut r = room.lock().unwrap();
        if v["t"] == "join" {
            let want = if v["seat"] == "defender" { 0 } else { 1 };
            let token = v["token"].as_str().unwrap_or("").to_string();
            let free = match &r.seats[want] { None => true, Some(s) => s.token == token || s.tx.is_none() };
            if !free { let _ = tx.send(json!({"t": "error", "text": "That side is already taken."}).to_string()); continue; }
            r.seats[want] = Some(Seat { token, tx: Some(tx.clone()) });
            seat = Some(want);
            catch_up(&r, want);
            broadcast_state(&r);
            continue;
        }
        let Some(me) = seat else { continue };
        if let Err(e) = handle(&mut r, me, &v) { let _ = tx.send(json!({"t": "error", "text": e}).to_string()); }
        broadcast_state(&r);
    }
    // Gone: keep the seat for its token, so the same browser can take it back.
    if let Some(me) = seat {
        let mut r = room.lock().unwrap();
        if let Some(s) = r.seats[me].as_mut() { s.tx = None; }
        broadcast_state(&r);
    }
    writer.abort();
}

fn send(r: &Room, seat: usize, v: &Value) {
    if let Some(Some(tx)) = r.seats[seat].as_ref().map(|s| s.tx.as_ref()) { let _ = tx.send(v.to_string()); }
}
fn lobby(r: &Room) -> Value {
    json!({"t": "lobby", "taken": r.seats.iter().map(|s| s.as_ref().is_some_and(|s| s.tx.is_some())).collect::<Vec<_>>(),
           "addrs": r.addrs, "level": r.m.level, "phase": r.m.phase.name()})
}
fn broadcast_state(r: &Room) {
    for seat in 0..2 {
        let name = ["defender", "attacker"][seat];
        let v = json!({"t": "state", "seat": name, "phase": r.m.phase.name(), "level": r.m.level,
                       "online": r.seats.iter().map(|s| s.as_ref().is_some_and(|s| s.tx.is_some())).collect::<Vec<_>>(),
                       "reconUsed": r.m.recon.len(), "addrs": r.addrs});
        send(r, seat, &v);
    }
}
/// Everything a (re)joining seat needs to pick up where the match is.
fn catch_up(r: &Room, seat: usize) {
    let m = &r.m;
    if seat == 0 { if let Some(d) = &m.defence { send(r, 0, &json!({"t": "mine", "defence": d})); } }
    if seat == 1 && m.phase != Phase::Defend { send(r, 1, &known_msg(m)); }
    if m.phase == Phase::Done { send(r, seat, &reveal_msg(m, true)); }
}

fn fresh(level: usize) -> Match {
    let mut m = Match { level, ..Match::default() };
    let mut s = Sim::new();
    s.load(level, u32::MAX);
    m.seen = s.seen;
    m
}

fn handle(r: &mut Room, me: usize, v: &Value) -> Result<(), String> {
    let t = v["t"].as_str().unwrap_or("");
    let m = &mut r.m;
    match (t, me, m.phase) {
        ("level", 0, Phase::Defend) => {
            let level = v["level"].as_u64().unwrap_or(0) as usize;
            if level >= levels::LEVELS.len() { return Err("No such building.".into()); }
            *m = fresh(level);
        }
        ("defend", 0, Phase::Defend) => {
            let d: Defence = serde_json::from_value(v["defence"].clone()).map_err(|_| "That defence couldn't be read.")?;
            check_defence(m.level, &d)?;
            m.defence = Some(d);
            m.phase = Phase::Recon;
            send(r, 1, &known_msg(&r.m));
        }
        ("recon", 1, Phase::Recon) => {
            let d: Drone = serde_json::from_value(v["drone"].clone()).map_err(|_| "That drone couldn't be read.")?;
            if d.k != RECON_KIND || d.route.is_empty() { return Err("A recon drone needs a route.".into()); }
            let msg = recon_run(m, d);
            if m.recon.len() >= RECON { m.phase = Phase::Attack; }
            send(r, 1, &msg);
        }
        ("endRecon", 1, Phase::Recon) => { m.phase = Phase::Attack; }
        ("attack", 1, Phase::Attack) => {
            let strike: Vec<Drone> = serde_json::from_value(v["strike"].clone()).map_err(|_| "That strike plan couldn't be read.")?;
            let cost: i64 = strike.iter().map(|d| sim::KINDS.get(d.k).map_or(1000, |p| p.cost)).sum();
            if strike.is_empty() || strike.len() > MAX_OBJ || cost > BUDGET { return Err("The strike team is empty or over budget.".into()); }
            if strike.iter().any(|d| d.k == RECON_KIND || d.route.is_empty()) { return Err("Every strike drone needs a route.".into()); }
            m.strike = strike;
            m.scouted = m.seen;
            m.phase = Phase::Done;
            let msg = reveal_msg(m, false);
            send(r, 0, &msg);
            send(r, 1, &msg);
        }
        ("newMatch", _, Phase::Done) => { let level = m.level; *m = fresh(level); }
        _ => return Err("That isn't possible right now.".into()),
    }
    Ok(())
}

/// The defence becomes simulation pieces exactly as the page builds them (`defence()` in web/index.src.html).
fn defence_pieces(level: usize, d: &Defence) -> Vec<(usize, Piece)> {
    let mut out = vec![];
    if let Some([x, y]) = d.core { out.push((0, Piece { kind: PieceKind::Core, x, y, w: 0, h: 0, a: 110, b: 0, up: true })); }
    let mut i = levels::LEVELS[level].len();
    for t in &d.traps {
        match t.t.as_str() {
            "sentry" => { out.push((i, Piece { kind: PieceKind::Sentry, x: t.x, y: t.y, w: 0, h: 0, a: 190, b: 10, up: true })); i += 1; }
            "floor" => { out.push((i, Piece { kind: PieceKind::Floor, x: t.x, y: t.y, w: t.w, h: t.h, a: 3, b: 0, up: true })); i += 1; }
            "door" => {
                let door = i;
                out.push((door, Piece { kind: PieceKind::Wall, x: t.x, y: t.y, w: t.w, h: t.h, a: 0, b: 0, up: false }));
                i += 1;
                if let (Some(px), Some(py)) = (t.px, t.py) {
                    out.push((i, Piece { kind: PieceKind::Plate, x: px - 70, y: py - 45, w: 140, h: 90, a: 3, b: door as i64, up: true }));
                    i += 1;
                }
            }
            _ => {}
        }
    }
    out
}
/// What a building's own hazards would cost a defender (as the page counts it). It comes out of the defence budget.
/// Breakable walls are free: they help the attacker.
fn built_in_value(level: usize) -> i64 {
    levels::LEVELS[level].iter().map(|p| match p.kind {
        PieceKind::Sentry => 30, PieceKind::Plate => 25, PieceKind::Floor => 5 + (p.w * p.h + 2499) / 2500, _ => 0,
    }).sum()
}
fn trap_cost(t: &Trap) -> i64 {
    match t.t.as_str() { "sentry" => 30, "door" => 25, "floor" => 5 + (t.w * t.h + 2499) / 2500, _ => 1000 }
}
/// Budget, room for the pieces, and everything inside the field. (The page also checks the core can be reached.)
fn check_defence(level: usize, d: &Defence) -> Result<(), String> {
    if d.traps.iter().map(trap_cost).sum::<i64>() > BUDGET - built_in_value(level) { return Err("That defence is over budget.".into()); }
    let pieces = defence_pieces(level, d);
    if pieces.iter().any(|(i, _)| *i >= MAPPED) { return Err("Too many traps for this building.".into()); }
    let inside = |p: &Piece| p.x >= 0 && p.y >= 0 && p.x + p.w <= 1000 && p.y + p.h <= 1200 && p.w <= 1000 && p.h <= 1200;
    if !pieces.iter().all(|(_, p)| inside(p)) { return Err("A trap is outside the building.".into()); }
    if d.traps.iter().any(|t| t.t == "door" && (t.px.is_none() || t.w.max(t.h) > 240)) { return Err("Every door trap needs its plate.".into()); }
    Ok(())
}

fn world(m: &Match) -> Sim {
    let mut s = Sim::new();
    s.load(m.level, u32::MAX);
    if let Some(d) = &m.defence { for (i, p) in defence_pieces(m.level, d) { s.put(i, p); } }
    s
}

/// The seen stretches of a piece as [level index, kind, x, y, w, h, a, b, up], rounded as the page does.
fn parts(i: usize, p: &Piece, mask: u32, out: &mut Vec<Value>) {
    let row = |x: i64, y: i64, w: i64, h: i64| json!([i, p.kind as i32, x, y, w, h, p.a, p.b, p.up as i32]);
    if p.kind != PieceKind::Wall { if mask != 0 { out.push(row(p.x, p.y, p.w, p.h)); } return; }
    let (long, len, n) = (p.w >= p.h, p.w.max(p.h), SEGS as i64);
    let at = |g: i64| (2 * len * g + n) / (2 * n); // Math.round(len * g / n)
    let mut g = 0;
    while g < n {
        if mask >> g & 1 == 0 { g += 1; continue; }
        let mut e = g;
        while e < n && mask >> e & 1 == 1 { e += 1; }
        let (a, b) = (at(g), at(e));
        out.push(if long { row(p.x + a, p.y, b - a, p.h) } else { row(p.x, p.y + a, p.w, b - a) });
        g = e;
    }
}
fn known_parts(s: &Sim, seen: &[u32; MAPPED]) -> Vec<Value> {
    let mut out = vec![];
    for k in 0..MAPPED { let p = s.pieces[k]; if p.kind != PieceKind::None { parts(k, &p, seen[k], &mut out); } }
    out
}
fn known_bits(seen: &[u32; MAPPED]) -> u32 { (0..MAPPED).filter(|&k| seen[k] != 0).fold(0, |b, k| b | 1 << k) }

/// The attacker's map: what has been seen, in the building's starting state, plus past flights.
fn known_msg(m: &Match) -> Value {
    let s = world(m);
    let mut base = Sim::new();
    base.load(m.level, u32::MAX);
    json!({"t": "known", "level": m.level, "parts": known_parts(&s, &m.seen), "seg": m.seen.to_vec(), "known": known_bits(&m.seen),
           "base": base.known, "runs": m.runs, "recon": m.recon})
}
fn reveal_msg(m: &Match, played: bool) -> Value {
    json!({"t": "reveal", "level": m.level, "defence": m.defence, "recon": m.recon, "strike": m.strike,
           "scouted": m.scouted.to_vec(), "played": played})
}

fn obj_row(s: &Sim, i: usize) -> Value {
    let o = &s.objs[i];
    json!([o.x * 10 / ONE, o.y * 10 / ONE, o.energy, o.state as i32, o.lx * 1000 / ONE, o.ly * 1000 / ONE, o.battery])
}

/// Fly one recon drone through the real building. The attacker gets a frame every 2 ticks with the
/// drone, the pieces seen so far (in their current state, only when they change) and jammed sentries.
fn recon_run(m: &mut Match, d: Drone) -> Value {
    let mut s = world(m);
    s.add_walker(d.k, d.x, d.t * 6, if d.r == 1 { Blocked::Skip } else { Blocked::Stop });
    for [x, y, w] in &d.route { s.waypoint(*x, *y, (*w as u32) * 6); }
    let (mut frames, mut path, mut last_parts) = (vec![], vec![], Value::Null);
    loop {
        s.step();
        let mut seen = m.seen;
        for (a, b) in seen.iter_mut().zip(s.seen) { *a |= b; }
        if (s.tick.is_multiple_of(4) || s.done) && s.objs[0].state as i32 != 0 { path.push(json!([s.objs[0].x * 10 / ONE, s.objs[0].y * 10 / ONE])); }
        if s.tick.is_multiple_of(2) || s.done {
            let now = json!(known_parts(&s, &seen));
            let jam: Vec<Value> = (0..MAPPED).filter(|&k| s.jam[k] > 0 && seen[k] != 0).map(|k| json!([k, s.jam[k]])).collect();
            let mut f = json!({"t": s.tick, "o": [obj_row(&s, 0)], "k": known_bits(&seen), "j": jam});
            if now != last_parts { f["p"] = now.clone(); last_parts = now; }
            frames.push(f);
        }
        if s.done { break; }
    }
    for (a, b) in m.seen.iter_mut().zip(s.seen) { *a |= b; }
    let ev: Vec<Value> = s.events[..s.n_ev].iter().map(|e| json!([e.tick, e.ev as i32, e.obj, e.piece, e.n])).collect();
    // Facts the story needs about pieces the events mention, but only ones the attacker has seen.
    let pc = known_parts(&s, &m.seen);
    // bits: pieces this flight saw, so the copy prints darker where several flights overlapped.
    let run = json!({"list": [d.clone()], "path": [path], "ev": ev, "end": [obj_row(&s, 0)], "pc": pc, "bits": s.known});
    m.recon.push(d);
    m.runs.push(run.clone());
    json!({"t": "run", "frames": frames, "run": run, "known": known_msg(m)})
}
