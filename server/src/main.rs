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
/// If an attack fails, the attacker goes again with one recon drone fewer (3, 2, 1), keeping the map.
const ROUNDS: usize = 3;
/// Between rounds the defender may add, move or remove this many traps. The core stays put.
const CHANGES: usize = 2;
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
    /// Removed between rounds: the trap's slot stays, so later traps keep their piece numbers.
    #[serde(default)] gone: bool,
}

#[derive(Deserialize, Serialize, Clone)]
struct Defence { core: Option<[i64; 2]>, traps: Vec<Trap> }

#[derive(Clone, Copy, PartialEq, Default)]
enum Phase { #[default] Defend, Revise, Recon, Attack, Done }
impl Phase {
    fn name(self) -> &'static str {
        match self { Phase::Defend => "defend", Phase::Revise => "revise", Phase::Recon => "recon", Phase::Attack => "attack", Phase::Done => "done" }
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
    /// The attacker's map when the final attack was committed, for the debrief.
    scouted: [u32; MAPPED],
    /// The round being played (1 to ROUNDS), and every finished round: its recon flights, strike team and result.
    round: usize,
    past: Vec<Value>,
    /// Traps the attacker saw in an earlier round, as they were then: (piece, round, parts). The defender may have
    /// changed them since; the attacker keeps them until a drone sees that trap again.
    last_seen: Vec<(usize, usize, Value)>,
    /// Pieces earlier runs changed (piece, standing): broken walls, collapsed floors, pressed plates and the doors
    /// they moved. Every later run in the match starts from them.
    damage: std::collections::BTreeMap<usize, bool>,
}

struct Seat { token: String, tx: Option<UnboundedSender<String>> }

/// One match. Seat 0 is the defender, seat 1 the attacker.
struct Room {
    id: String,
    name: String,
    m: Match,
    seats: [Option<Seat>; 2],
    addrs: Vec<String>,
    /// When the last connected player left, so empty rooms can be tidied away.
    empty_since: Option<std::time::Instant>,
}
impl Room {
    fn online(&self) -> [bool; 2] { [0, 1].map(|i| self.seats[i].as_ref().is_some_and(|s| s.tx.is_some())) }
}
/// Rooms nobody has been connected to for this long are removed.
const EMPTY_ROOM_SECS: u64 = 15 * 60;

/// Every room, plus the browsers in the lobby (not seated anywhere), who get the room list as it changes.
#[derive(Default)]
struct Hub {
    rooms: std::collections::BTreeMap<String, Room>,
    lobby: Vec<(u64, UnboundedSender<String>)>,
    addrs: Vec<String>,
    next: u64,
}

type Shared = Arc<Mutex<Hub>>;

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8787);
    let addrs = lan_addresses(port);
    let hub = Hub { addrs: addrs.clone(), ..Hub::default() };
    let app = Router::new().route("/", get(page)).route("/ws", get(socket)).with_state(Arc::new(Mutex::new(hub)));
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await.expect("port in use? set PORT to another one");
    println!("POST-U-LATE LAN server (build {}). Open one of these in a browser on the same network:", build_stamp());
    for a in &addrs { println!("  {a}"); }
    axum::serve(listener, app).await.expect("server stopped");
}

/// The game page is built into the server, so a running server always serves the page it was built with.
/// (Reading it from disk let an old server hand out a newer page, and the two disagreed about the match.)
/// `./build.sh` writes web/index.html before building the server, and Cargo rebuilds the server when it changes.
const PAGE: &str = include_str!("../../web/index.html");
/// Bumped whenever the page and server change what they say to each other. The page carries the same number
/// and tells the player to reload if they differ (a tab left open across a server update).
const PROTOCOL: u32 = 5;

/// The build stamp build.sh wrote into the page (const BUILD="..."). Tabs compare theirs with it.
fn build_stamp() -> &'static str {
    PAGE.split_once("const BUILD=\"").and_then(|(_, rest)| rest.split_once('"')).map_or("", |(stamp, _)| stamp)
}

/// The game page, marked as served by this server so it plays over the network.
async fn page() -> impl IntoResponse {
    Html(PAGE.replacen("<head>", "<head><script>window.LAN=true</script>", 1))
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

async fn socket(ws: WebSocketUpgrade, State(hub): State<Shared>) -> impl IntoResponse {
    ws.on_upgrade(move |s| client(s, hub))
}

/// One browser. It starts in the lobby, where it can create a room or take a side in one; a token lets it take
/// the same seat back after a drop, and "leave" returns it to the lobby.
async fn client(socket: WebSocket, hub: Shared) {
    let (mut sink, mut stream) = socket.split();
    let (tx, mut rx) = unbounded_channel::<String>();
    let writer = tokio::spawn(async move {
        while let Some(text) = rx.recv().await { if sink.send(Message::Text(text.into())).await.is_err() { break; } }
    });
    let me_id = { let mut h = hub.lock().unwrap(); h.next += 1; let id = h.next; h.lobby.push((id, tx.clone())); let _ = tx.send(lobby_msg(&mut h).to_string()); id };
    let mut here: Option<(String, usize)> = None;
    while let Some(Ok(msg)) = stream.next().await {
        let Message::Text(text) = msg else { continue };
        let Ok(v) = serde_json::from_str::<Value>(&text) else { continue };
        let mut h = hub.lock().unwrap();
        let err = |e: &str| { let _ = tx.send(json!({"t": "error", "text": e}).to_string()); };
        match v["t"].as_str().unwrap_or("") {
            "create" => {
                let name: String = v["name"].as_str().unwrap_or("").trim().chars().filter(|c| !c.is_control()).take(24).collect();
                let id = room_code(&h);
                let name = if name.is_empty() { format!("Room {id}") } else { name };
                let addrs = h.addrs.clone();
                h.rooms.insert(id.clone(), Room { id: id.clone(), name, m: fresh(0), seats: [None, None], addrs, empty_since: Some(std::time::Instant::now()) });
                let _ = tx.send(json!({"t": "created", "room": id}).to_string());
                broadcast_lobby(&mut h);
            }
            "join" => {
                let id = v["room"].as_str().unwrap_or("").to_string();
                let want = if v["seat"] == "defender" { 0 } else { 1 };
                let token = v["token"].as_str().unwrap_or("").to_string();
                let Some(r) = h.rooms.get_mut(&id) else { err("That room is gone. Pick another or create one."); continue };
                let free = match &r.seats[want] { None => true, Some(s) => s.token == token || s.tx.is_none() };
                if !free { err("That side is already taken."); continue; }
                // Leaving any other seat first: one browser plays one side at a time.
                if let Some((old, seat)) = here.take() { if let Some(o) = h.rooms.get_mut(&old) { o.seats[seat] = None; broadcast_state(o); } }
                let r = h.rooms.get_mut(&id).unwrap();
                r.seats[want] = Some(Seat { token, tx: Some(tx.clone()) });
                r.empty_since = None;
                here = Some((id.clone(), want));
                catch_up(r, want);
                broadcast_state(r);
                h.lobby.retain(|(c, _)| *c != me_id);
                broadcast_lobby(&mut h);
            }
            "leave" => {
                if let Some((id, seat)) = here.take() {
                    if let Some(r) = h.rooms.get_mut(&id) { r.seats[seat] = None; if r.online() == [false, false] { r.empty_since = Some(std::time::Instant::now()); } broadcast_state(r); }
                }
                if !h.lobby.iter().any(|(c, _)| *c == me_id) { h.lobby.push((me_id, tx.clone())); }
                broadcast_lobby(&mut h);
            }
            _ => {
                let Some((id, me)) = here.clone() else { continue };
                let Some(r) = h.rooms.get_mut(&id) else { continue };
                if let Err(e) = handle(r, me, &v) { err(&e); }
                broadcast_state(r);
                broadcast_lobby(&mut h);
            }
        }
    }
    // Gone: keep the seat for its token, so the same browser can take it back.
    let mut h = hub.lock().unwrap();
    h.lobby.retain(|(c, _)| *c != me_id);
    if let Some((id, me)) = here {
        if let Some(r) = h.rooms.get_mut(&id) {
            if let Some(s) = r.seats[me].as_mut() { s.tx = None; }
            if r.online() == [false, false] { r.empty_since = Some(std::time::Instant::now()); }
            broadcast_state(r);
        }
    }
    broadcast_lobby(&mut h);
    writer.abort();
}

/// A short room code nobody else is using, like "K7QD" (letters and digits that are hard to mix up).
fn room_code(h: &Hub) -> String {
    const ABC: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut n = h.next.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
    loop {
        let code: String = (0..4).map(|_| { n = n.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ABC[(n >> 33) as usize % ABC.len()] as char }).collect();
        if !h.rooms.contains_key(&code) { return code; }
    }
}

fn send(r: &Room, seat: usize, v: &Value) {
    if let Some(Some(tx)) = r.seats[seat].as_ref().map(|s| s.tx.as_ref()) { let _ = tx.send(v.to_string()); }
}
/// The room list everyone in the lobby sees. Rooms nobody has been in for a while are removed first.
fn lobby_msg(h: &mut Hub) -> Value {
    h.rooms.retain(|_, r| r.empty_since.is_none_or(|t| t.elapsed().as_secs() < EMPTY_ROOM_SECS));
    let rooms: Vec<Value> = h.rooms.values().map(|r| json!({"id": r.id, "name": r.name, "level": r.m.level, "phase": r.m.phase.name(),
        "round": r.m.round, "taken": r.online()})).collect();
    json!({"t": "lobby", "protocol": PROTOCOL, "build": build_stamp(), "rooms": rooms, "addrs": h.addrs})
}
fn broadcast_lobby(h: &mut Hub) {
    let msg = lobby_msg(h).to_string();
    for (_, tx) in &h.lobby { let _ = tx.send(msg.clone()); }
}
fn broadcast_state(r: &Room) {
    for seat in 0..2 {
        let name = ["defender", "attacker"][seat];
        let v = json!({"t": "state", "seat": name, "room": r.id, "roomName": r.name, "phase": r.m.phase.name(), "level": r.m.level,
                       "online": r.online(), "reconUsed": r.m.recon.len(), "round": r.m.round, "addrs": r.addrs});
        send(r, seat, &v);
    }
}
/// Everything a (re)joining seat needs to pick up where the match is.
fn catch_up(r: &Room, seat: usize) {
    let m = &r.m;
    if seat == 0 { if let Some(d) = &m.defence { send(r, 0, &json!({"t": "mine", "defence": d})); } }
    if seat == 0 && m.phase == Phase::Revise { send(r, 0, &json!({"t": "mine", "defence": m.defence})); }
    if seat == 0 && !m.damage.is_empty() { send(r, 0, &json!({"t": "damage", "damage": damage_json(m)})); }
    if seat == 1 && m.phase != Phase::Defend { send(r, 1, &known_msg(m)); }
    if m.phase == Phase::Done { send(r, seat, &reveal_msg(m, true)); }
}

fn fresh(level: usize) -> Match {
    let mut m = Match { level, round: 1, ..Match::default() };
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
            let (msg, _) = fly(m, vec![d.clone()]);
            m.recon.push(d);
            if m.recon.len() >= RECON + 1 - m.round { m.phase = Phase::Attack; }
            let msg = with_known(msg, m);
            send(r, 1, &msg);
        }
        ("endRecon", 1, Phase::Recon) => { m.phase = Phase::Attack; }
        ("attack", 1, Phase::Attack) => {
            let strike: Vec<Drone> = serde_json::from_value(v["strike"].clone()).map_err(|_| "That strike plan couldn't be read.")?;
            let cost: i64 = strike.iter().map(|d| sim::KINDS.get(d.k).map_or(1000, |p| p.cost)).sum();
            if strike.is_empty() || strike.len() > MAX_OBJ || cost > BUDGET { return Err("The strike team is empty or over budget.".into()); }
            if strike.iter().any(|d| d.k == RECON_KIND || d.route.is_empty()) { return Err("Every strike drone needs a route.".into()); }
            if !strike.iter().any(|d| sim::KINDS[d.k].wins) { return Err("The strike team needs a drone that can capture the core.".into()); }
            // Fly the strike team here too: its result decides whether there is another round, and what it saw
            // joins the attacker's map.
            let before = m.seen;
            let damage_before = damage_json(m);
            let (msg, won) = fly(m, strike.clone());
            m.past.push(json!({"recon": m.recon, "strike": strike, "won": won, "defence": m.defence}));
            m.strike = strike.clone();
            if won || m.round >= ROUNDS {
                // The match is over: reveal everything to both players, who play the last attack themselves.
                m.scouted = before;
                m.phase = Phase::Done;
                let msg = reveal_msg(m, false);
                send(r, 0, &msg);
                send(r, 1, &msg);
            } else {
                // Another round. The attacker watches the failed attack as a replay of what its drones saw;
                // the defender, who knows everything, plays it out locally.
                // The round is over: traps seen in it become last-seen snapshots in their current positions.
                let round = m.round;
                let s = world(m);
                for k in levels::LEVELS[m.level].len()..MAPPED {
                    if m.seen[k] == 0 { continue; }
                    let mut rows = vec![];
                    parts(k, &s.pieces[k], if s.pieces[k].kind == PieceKind::Wall { m.seen[k] } else { 1 }, &mut rows);
                    m.last_seen.retain(|(j, _, _)| *j != k);
                    m.last_seen.push((k, round, json!(rows)));
                    m.seen[k] = 0;
                }
                m.round += 1;
                m.recon.clear();
                m.phase = Phase::Revise;
                let msg = with_known(msg, m);
                send(r, 1, &msg);
                // The defender replays the attack locally, from the damage as it stood, then gets the new damage.
                send(r, 0, &json!({"t": "strike", "list": strike, "round": round, "damage": damage_before}));
                send(r, 0, &json!({"t": "damage", "damage": damage_json(&r.m)}));
            }
        }
        ("revise", 0, Phase::Revise) => {
            let d: Defence = serde_json::from_value(v["defence"].clone()).map_err(|_| "Those changes couldn't be read.")?;
            let old = m.defence.clone().ok_or("No defence to change.")?;
            if d.core != old.core { return Err("The core stays where it is.".into()); }
            if d.traps.len() < old.traps.len() { return Err("A removed trap keeps its slot.".into()); }
            let same = |a: &Trap, b: &Trap| (&a.t, a.x, a.y, a.w, a.h, a.px, a.py) == (&b.t, b.x, b.y, b.w, b.h, b.px, b.py);
            let changed = d.traps.iter().enumerate().filter(|(i, t)| match old.traps.get(*i) {
                None => !t.gone,
                Some(o) => t.gone != o.gone || (!t.gone && !same(t, o)),
            }).count();
            if changed > CHANGES { return Err(format!("Only {CHANGES} changes are allowed between rounds.")); }
            check_defence(m.level, &d)?;
            // A trap that was added, moved or removed starts fresh; damage to everything else stays.
            let (was, now) = (defence_pieces(m.level, &old), defence_pieces(m.level, &d));
            let same = |a: &Piece, b: &Piece| (a.kind as i32, a.x, a.y, a.w, a.h) == (b.kind as i32, b.x, b.y, b.w, b.h);
            for (k, p) in was.iter().chain(now.iter()) {
                let other = if was.iter().any(|(j, _)| j == k) { now.iter().find(|(j, _)| j == k) } else { was.iter().find(|(j, _)| j == k) };
                if !other.is_some_and(|(_, q)| same(p, q)) { m.damage.remove(k); }
            }
            m.defence = Some(d);
            m.phase = Phase::Recon;
            send(r, 1, &known_msg(&r.m));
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
        if t.gone { i += if t.t == "door" && t.px.is_some() { 2 } else { 1 }; continue; }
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
        PieceKind::Sentry => 30, PieceKind::Plate => 25, PieceKind::Floor => floor_cost(p.w, p.h), _ => 0,
    }).sum()
}
/// A placed sentry must stay this far from every entrance (its 190 range plus a margin), as the page enforces.
const ENTRY_GAP: i64 = 240;
/// Entrances: openings in the public street-side wall (doorways, gaps, breakable windows), as (x0, x1, y).
fn entrances(level: usize) -> Vec<(i64, i64, i64)> {
    let lv = levels::LEVELS[level];
    let public = |i: usize| levels::PUBLIC[level] >> i & 1 == 1;
    let street: Vec<&Piece> = lv.iter().enumerate().filter(|(i, p)| public(*i) && p.kind == PieceKind::Wall && p.y > 600).map(|(_, p)| p).collect();
    let y = street.iter().map(|p| p.y).max().unwrap_or(1100);
    let mut solid: Vec<&&Piece> = street.iter().filter(|p| p.up && p.a == 0).collect();
    solid.sort_by_key(|p| p.x);
    let (mut out, mut at) = (vec![], 0);
    for p in solid { if p.x > at + 1 { out.push((at, p.x, y)); } at = at.max(p.x + p.w); }
    if at < 999 { out.push((at, 1000, y)); }
    out
}
/// A weak floor costs 8 plus 1 for every 1,600 square units (40 x 40), as the page counts it.
fn floor_cost(w: i64, h: i64) -> i64 { 8 + (w * h + 1599) / 1600 }
/// Weak floors keep the same distance from entrances as sentries, measured from the nearest part of the floor.
fn rect_near_entrance(level: usize, x: i64, y: i64, w: i64, h: i64) -> bool {
    entrances(level).iter().any(|&(x0, x1, ey)| { let dx = (x0 - (x + w)).max(0).max(x - x1); let dy = (ey - (y + h)).max(0).max(y - ey); dx * dx + dy * dy < ENTRY_GAP * ENTRY_GAP })
}
fn near_entrance(level: usize, x: i64, y: i64) -> bool {
    entrances(level).iter().any(|&(x0, x1, ey)| { let dx = (x0 - x).max(0).max(x - x1); let dy = y - ey; dx * dx + dy * dy < ENTRY_GAP * ENTRY_GAP })
}
fn trap_cost(t: &Trap) -> i64 {
    if t.gone { return 0; }
    match t.t.as_str() { "sentry" => 30, "door" => 25, "floor" => floor_cost(t.w, t.h), _ => 1000 }
}
/// Budget, room for the pieces, and everything inside the field. (The page also checks the core can be reached.)
fn check_defence(level: usize, d: &Defence) -> Result<(), String> {
    let (cost, allowed) = (d.traps.iter().map(trap_cost).sum::<i64>(), BUDGET - built_in_value(level));
    if cost > allowed {
        return Err(format!("That defence costs {cost}, but this building allows {allowed} (its own hazards use {} of the {BUDGET}). If your screen showed less, reload the page.", BUDGET - allowed));
    }
    let pieces = defence_pieces(level, d);
    if pieces.iter().any(|(i, _)| *i >= MAPPED) { return Err("Too many traps for this building.".into()); }
    let inside = |p: &Piece| p.x >= 0 && p.y >= 0 && p.x + p.w <= 1000 && p.y + p.h <= 1200 && p.w <= 1000 && p.h <= 1200;
    if !pieces.iter().all(|(_, p)| inside(p)) { return Err("A trap is outside the building.".into()); }
    if d.traps.iter().any(|t| t.t == "door" && (t.px.is_none() || t.w.max(t.h) > 240)) { return Err("Every door trap needs its plate.".into()); }
    // Plates and weak floors can't overlap (the building's own included): a plate on a floor could only be pressed
    // by losing the drone on it.
    let mut all: Vec<Piece> = levels::LEVELS[level].to_vec();
    for (i, p) in &pieces { if *i < all.len() { all[*i] = *p; } else { all.push(*p); } }
    let hit = |a: &Piece, b: &Piece| a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
    if all.iter().any(|p| p.kind == PieceKind::Plate && all.iter().any(|f| f.kind == PieceKind::Floor && hit(p, f))) { return Err("A plate can't sit on a weak floor.".into()); }
    if d.traps.iter().any(|t| !t.gone && t.t == "floor" && rect_near_entrance(level, t.x, t.y, t.w, t.h)) { return Err(format!("A weak floor is too close to an entrance (it must be at least {ENTRY_GAP} away).")); }
    if d.traps.iter().any(|t| !t.gone && t.t == "sentry" && near_entrance(level, t.x, t.y)) { return Err(format!("A sentry is too close to an entrance (it must be at least {ENTRY_GAP} away).")); }
    Ok(())
}

fn world(m: &Match) -> Sim {
    let mut s = Sim::new();
    s.load(m.level, u32::MAX);
    if let Some(d) = &m.defence { for (i, p) in defence_pieces(m.level, d) { s.put(i, p); } }
    for (&k, &up) in &m.damage { s.set_up(k, up); }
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
           "base": base.known, "runs": m.runs, "recon": m.recon, "round": m.round,
           "ghosts": m.last_seen.iter().filter(|(k, _, _)| m.seen[*k] == 0).map(|(k, r, p)| json!([k, r, p])).collect::<Vec<_>>()})
}
fn reveal_msg(m: &Match, played: bool) -> Value {
    json!({"t": "reveal", "level": m.level, "defence": m.defence, "round": m.round, "past": m.past, "strike": m.strike,
           "scouted": m.scouted.to_vec(), "played": played})
}

fn obj_row(s: &Sim, i: usize) -> Value {
    let o = &s.objs[i];
    json!([o.x * 10 / ONE, o.y * 10 / ONE, o.energy, o.state as i32, o.lx * 1000 / ONE, o.ly * 1000 / ONE, o.battery])
}

/// Fly drones through the real building: a recon drone, or a strike team. The attacker gets a frame every 2 ticks
/// with the drones, the pieces seen so far (in their current state, only when they change) and jammed sentries.
/// What they saw joins the attacker's map. Returns the message for the attacker and whether the core was reached.
fn fly(m: &mut Match, list: Vec<Drone>) -> (Value, bool) {
    let mut s = world(m);
    for d in &list {
        s.add_walker(d.k, d.x, d.t * 6, if d.r == 1 { Blocked::Skip } else { Blocked::Stop });
        for [x, y, w] in &d.route { s.waypoint(*x, *y, (*w as u32) * 6); }
    }
    let n = list.len();
    let start: Vec<bool> = s.pieces.iter().map(|p| p.up).collect();
    let (mut frames, mut paths, mut last_parts) = (vec![], vec![vec![]; n], Value::Null);
    let mut won = false;
    loop {
        s.step();
        won |= s.won;
        let mut seen = m.seen;
        for (a, b) in seen.iter_mut().zip(s.seen) { *a |= b; }
        if s.tick.is_multiple_of(4) || s.done {
            for (i, p) in paths.iter_mut().enumerate() { if s.objs[i].state as i32 != 0 { p.push(json!([s.objs[i].x * 10 / ONE, s.objs[i].y * 10 / ONE])); } }
        }
        if s.tick.is_multiple_of(2) || s.done {
            let now = json!(known_parts(&s, &seen));
            let jam: Vec<Value> = (0..MAPPED).filter(|&k| s.jam[k] > 0 && seen[k] != 0).map(|k| json!([k, s.jam[k]])).collect();
            let mut f = json!({"t": s.tick, "o": (0..n).map(|i| obj_row(&s, i)).collect::<Vec<_>>(), "k": known_bits(&seen), "j": jam});
            if now != last_parts { f["p"] = now.clone(); last_parts = now; }
            frames.push(f);
        }
        if s.done { break; }
    }
    for (a, b) in m.seen.iter_mut().zip(s.seen) { *a |= b; }
    // Whatever this run broke, collapsed or pressed stays that way for the rest of the match.
    for (k, p) in s.pieces.iter().enumerate() { if p.kind != PieceKind::None && p.up != start[k] { m.damage.insert(k, p.up); } }
    let ev: Vec<Value> = s.events[..s.n_ev].iter().map(|e| json!([e.tick, e.ev as i32, e.obj, e.piece, e.n])).collect();
    // Facts the story needs about pieces the events mention, but only ones the attacker has seen.
    let pc = known_parts(&s, &m.seen);
    // bits: pieces this flight saw, so the copy prints darker where several flights overlapped.
    let run = json!({"list": list, "path": paths, "ev": ev, "end": (0..n).map(|i| obj_row(&s, i)).collect::<Vec<_>>(),
                     "pc": pc, "bits": s.known, "round": m.round, "won": won});
    m.runs.push(run.clone());
    (json!({"t": "run", "frames": frames, "run": run}), won)
}
/// The damage as the page stores it: {piece: 1 standing / 0 not}.
fn damage_json(m: &Match) -> Value { json!(m.damage.iter().map(|(k, up)| (k.to_string(), json!(*up as i32))).collect::<serde_json::Map<String, Value>>()) }
/// Attach the attacker's updated map, so the replay ends on it.
fn with_known(mut msg: Value, m: &Match) -> Value { msg["known"] = known_msg(m); msg }
