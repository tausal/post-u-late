//! Blind launch: the simulation.
//!
//! The outer shell of the building is public; what the defender put inside is
//! not, and the attacker's drones map it by seeing it. Drones move by their
//! physical properties and the routes their player drew, nothing else. Once both
//! players have chosen, the outcome is fixed.
//!
//! Rules that keep a launch exactly repeatable: integers only, a fixed tick,
//! objects always processed in index order, no randomness, no clock.
#![no_std]
pub mod levels;
pub mod trig;
use trig::{cos, isqrt, sin};

/// Fixed-point scale: 4096 = one unit of distance.
pub const ONE: i64 = 4096;
pub const W: i64 = 1000;
pub const H: i64 = 1200;
pub const TICKS_PER_SEC: u32 = 60;
pub const MAX_TICKS: u32 = 2700;
pub const MAX_OBJ: usize = 6;
/// Pieces in one world. A level uses at most `MAPPED` of them; a forecast world built
/// from partly seen walls can need more, because each seen stretch becomes its own piece.
pub const MAX_PIECES: usize = 48;
/// Pieces whose mapping is tracked (bit per piece in `known`). Every level fits in this.
pub const MAPPED: usize = 32;
/// Each wall is mapped in this many stretches along its length; seeing one maps only that stretch.
pub const SEGS: u32 = 16;
const FULL: u32 = (1 << SEGS) - 1;
pub const MAX_EVENTS: usize = 200;
pub const RADIUS: i64 = 14;
/// Most waypoints one route can hold.
pub const MAX_WP: usize = 12;
/// Ticks without getting closer to the next waypoint before a walker counts as blocked.
const STUCK: u32 = 45;
/// Half-angle of every drone's camera: it sees 45 degrees either side of where it points.
/// As a cosine scaled by ONE (cos 45 degrees = 0.7071).
const CONE_COS: i64 = 2896;
/// How far a hovering drone pans each tick, in half degrees (3 degrees: a full turn in 2 seconds).
const SPIN: i64 = 6;
/// EMP: a drone carrying a pulse fires it when an active sentry it can see comes within EMP_TRIGGER
/// (just outside a standard sentry's 190 range). Every sentry within EMP_REACH that it can see
/// stops firing for JAM ticks (5 seconds).
const EMP_TRIGGER: i64 = 230;
const EMP_REACH: i64 = 280;
const JAM: u32 = 300;

/// The physical properties. An object type is nothing more than this data.
#[derive(Clone, Copy)]
pub struct Props {
    /// Breaks walls, collapses floors, presses plates.
    pub weight: i64,
    /// Percent of the speed into a wall that comes back out.
    pub bounce: i64,
    /// How far it glides: each tick it loses 1/glide of its speed.
    pub glide: i64,
    /// Heat signature. Sentries drain it, and fire at whoever has the most.
    pub energy: i64,
    /// Walking speed along a route, in tenths of a unit per tick.
    pub walk: i64,
    /// Sensor range: anything within it, inside the camera cone and in line of sight gets mapped.
    pub sense: i64,
    /// Ticks of battery once active; 0 means it lasts the whole run.
    pub battery: u32,
    /// Whether reaching the core wins. Recon drones can spot the core but not take it.
    pub wins: bool,
    /// EMP pulses carried.
    pub pulses: u32,
    pub cost: i64,
}
pub const KINDS: [Props; 6] = [
    // breacher: heavy, hardly bounces, short sensors
    Props { weight: 9, bounce: 20, glide: 700, energy: 600, walk: 26, sense: 90, battery: 0, wins: true, pulses: 0, cost: 30 },
    // recon drone: light, long-range camera, limited battery (12 seconds), one EMP pulse
    Props { weight: 1, bounce: 90, glide: 600, energy: 400, walk: 30, sense: 320, battery: 720, wins: false, pulses: 1, cost: 10 },
    // runner: the fastest walker, glides a long way
    Props { weight: 2, bounce: 40, glide: 1600, energy: 400, walk: 40, sense: 150, battery: 0, wins: true, pulses: 0, cost: 20 },
    // anchor: heavy enough for most plates, stops quickly
    Props { weight: 4, bounce: 25, glide: 250, energy: 800, walk: 22, sense: 90, battery: 0, wins: true, pulses: 0, cost: 15 },
    // decoy (support): runs hot, so sentries go for it first; can't capture the core
    Props { weight: 2, bounce: 60, glide: 500, energy: 3000, walk: 30, sense: 120, battery: 0, wins: false, pulses: 0, cost: 20 },
    // emp drone (support): one pulse that jams nearby sentries; can't capture the core
    Props { weight: 2, bounce: 40, glide: 600, energy: 400, walk: 30, sense: 120, battery: 0, wins: false, pulses: 1, cost: 25 },
];

#[derive(Clone, Copy, PartialEq)]
#[repr(i32)]
pub enum PieceKind { None = 0, Wall = 1, Floor = 2, Plate = 3, Heat = 4, Sentry = 5, Core = 6 }

/// `a`, `b` by kind. Wall: strength (0 = unbreakable). Floor: weight it holds.
/// Plate: weight needed, index of the wall it toggles. Core: the target.
/// Sentry: range, energy drained per tick.
/// `up` = standing/intact; a gate that starts open is a wall with `up: false`.
#[derive(Clone, Copy)]
pub struct Piece { pub kind: PieceKind, pub x: i64, pub y: i64, pub w: i64, pub h: i64, pub a: i64, pub b: i64, pub up: bool }
pub const NO_PIECE: Piece = Piece { kind: PieceKind::None, x: 0, y: 0, w: 0, h: 0, a: 0, b: 0, up: false };

#[derive(Clone, Copy, PartialEq)]
#[repr(i32)]
pub enum State { Waiting = 0, Active = 1, Fell = 2, Drained = 3, Left = 4, Core = 5, Flat = 6 }

/// One point of a player-drawn route; `wait` is ticks to hold there before moving on.
#[derive(Clone, Copy)]
pub struct Waypoint { pub x: i64, pub y: i64, pub wait: u32 }
const NO_WP: Waypoint = Waypoint { x: 0, y: 0, wait: 0 };

/// What a walker does when it stops getting closer to its next waypoint. The player chooses it.
#[derive(Clone, Copy, PartialEq)]
#[repr(i32)]
pub enum Blocked { Stop = 0, Skip = 1 }

#[derive(Clone, Copy)]
pub struct Obj {
    pub p: Props, pub kind: usize,
    pub x: i64, pub y: i64, pub vx: i64, pub vy: i64,
    pub energy: i64, pub release: u32, pub state: State,
    pub slow: u32, last_hit: i64, last_hit_tick: u32, locked: bool,
    /// A walker follows its route; otherwise it flies ballistically from its launch.
    pub walking: bool, pub rule: Blocked,
    pub route: [Waypoint; MAX_WP], pub n_wp: usize, pub wp: usize,
    hold: u32, best: i64, stuck: u32,
    /// Where the camera points, as a unit vector scaled by ONE. Battery left, in ticks.
    pub lx: i64, pub ly: i64, pub battery: u32,
    pub pulses: u32,
}
const IDLE: Obj = Obj { p: KINDS[0], kind: 0, x: 0, y: 0, vx: 0, vy: 0, energy: 0, release: 0, state: State::Waiting, slow: 0, last_hit: -1, last_hit_tick: 0, locked: false,
    walking: false, rule: Blocked::Stop, route: [NO_WP; MAX_WP], n_wp: 0, wp: 0, hold: 0, best: i64::MAX, stuck: 0, lx: 0, ly: -ONE, battery: 0, pulses: 0 };

#[derive(Clone, Copy, PartialEq)]
#[repr(i32)]
/// `Spotted`: a drone mapped `piece`. `Blocked`: `n` is the rule applied (0 stop, 1 skip ahead). `Arrived`: finished its route. `Flat`: its battery ran out. `Pulse`: fired its EMP, jamming `n` sentries.
pub enum Ev { Spotted = 1, Hit = 2, Break = 3, Collapse = 4, Fell = 5, Plate = 6, Lock = 7, Drained = 8, Left = 10, Core = 11, Blocked = 12, Arrived = 13, Flat = 14, Pulse = 15 }
/// What happened, to whom, and why: `piece` is the cause, `n` the number behind it.
#[derive(Clone, Copy)]
pub struct Event { pub tick: u32, pub ev: Ev, pub obj: i32, pub piece: i32, pub n: i32 }

/// The player's whole input for one object: the initial conditions.
#[derive(Clone, Copy)]
pub struct Launch { pub kind: usize, pub x: i64, /** half degrees, 0 = straight up */ pub heading: i64, /** tenths of a unit per tick */ pub speed: i64, pub release: u32 }

pub struct Sim {
    pub tick: u32, pub done: bool, pub won: bool,
    pub objs: [Obj; MAX_OBJ], pub n: usize,
    pub pieces: [Piece; MAX_PIECES],
    /// Bit per piece the attacker has mapped any of. The public shell starts mapped.
    pub known: u32,
    /// Per piece, which of its `SEGS` stretches have been seen. Non-wall pieces are all or nothing.
    pub seen: [u32; MAPPED],
    /// Off in a forecast world, which only holds what is already mapped.
    pub mapping: bool,
    /// Per piece, ticks a sentry stays jammed by an EMP.
    pub jam: [u32; MAX_PIECES],
    pub events: [Event; MAX_EVENTS], pub n_ev: usize,
}

impl Sim {
    pub const fn new() -> Sim {
        Sim { tick: 0, done: false, won: false, n: 0, n_ev: 0, known: 0, seen: [0; MAPPED], mapping: true, jam: [0; MAX_PIECES],
            objs: [IDLE; MAX_OBJ],
            pieces: [NO_PIECE; MAX_PIECES],
            events: [Event { tick: 0, ev: Ev::Hit, obj: 0, piece: 0, n: 0 }; MAX_EVENTS] }
    }
    /// `exists` limits the world to some pieces. A forecast passes only what the
    /// attacker has mapped, so it can't give away the rest.
    pub fn load(&mut self, level: usize, exists: u32) {
        *self = Sim::new();
        let lv = level % levels::LEVELS.len();
        for (i, p) in levels::LEVELS[lv].iter().enumerate() { if exists >> i & 1 == 1 { self.pieces[i] = *p; } }
        self.known = levels::PUBLIC[lv];
        for k in 0..MAPPED { if self.known >> k & 1 == 1 { self.seen[k] = FULL; } }
    }
    /// An empty world with mapping off, for a forecast built piece by piece with `put`.
    pub fn blank(&mut self) { *self = Sim::new(); self.mapping = false; }
    /// An empty world with mapping on, for a building designed at runtime (the level editor): add its pieces with
    /// `put`, then mark its outer shell with `public`.
    pub fn custom(&mut self) { *self = Sim::new(); }
    /// The pieces both players see from the start (bit per piece), as `levels::PUBLIC` does for built-in buildings.
    pub fn public(&mut self, mask: u32) {
        self.known = mask;
        for k in 0..MAPPED { if mask >> k & 1 == 1 { self.seen[k] = FULL; } }
    }
    pub fn put(&mut self, k: usize, p: Piece) { if k < MAX_PIECES { self.pieces[k] = p; } }
    /// Set whether piece `k` is standing: damage from earlier runs (a broken wall, a collapsed floor, a pressed plate
    /// and the door it moved) carries over into later ones.
    pub fn set_up(&mut self, k: usize, up: bool) { if k < MAX_PIECES && self.pieces[k].kind != PieceKind::None { self.pieces[k].up = up; } }

    /// Map some stretches of piece `k`. The first sighting of a piece is logged.
    fn mark(&mut self, i: usize, k: usize, segs: u32) {
        if !self.mapping || k >= MAPPED || segs & !self.seen[k] == 0 { return; }
        let first = self.seen[k] == 0;
        self.seen[k] |= segs;
        self.known |= 1 << k;
        if first { self.log(Ev::Spotted, i, k as i64, 0); }
    }
    /// Map piece `k` completely: floors, plates, sentries and the core are all or nothing.
    fn reveal(&mut self, i: usize, k: usize) { self.mark(i, k, FULL); }
    /// A drone maps whatever its camera sees: in range, inside the cone, in line of sight.
    /// A wall is checked stretch by stretch and only the stretches seen are mapped;
    /// other pieces are checked at points across them and mapped whole once any is seen.
    /// Only what is still unmapped is checked, so this gets cheap once the map fills in.
    fn scan(&mut self, i: usize) {
        if !self.mapping { return; }
        let o = self.objs[i];
        let r = o.p.sense * ONE;
        for k in 0..MAPPED {
            let p = self.pieces[k];
            if self.seen[k] == FULL || p.kind == PieceKind::None { continue; }
            let (nx, ny) = nearest(&p, o.x, o.y);
            let (dx, dy) = (nx - o.x, ny - o.y);
            if dx.abs() > r || dy.abs() > r || dx * dx + dy * dy > r * r { continue; }
            if p.kind == PieceKind::Wall {
                let mut got = 0;
                for g in 0..SEGS {
                    if self.seen[k] >> g & 1 == 1 { continue; }
                    let (x, y) = seg_mid(&p, g);
                    if self.sees(&o, x, y, k) { got |= 1 << g; }
                }
                // A short wall seen end-on: its nearest point still counts.
                if got == 0 && self.sees(&o, nx, ny, k) { got = 1 << seg_at(&p, nx, ny); }
                if got != 0 { self.mark(i, k, got); }
                continue;
            }
            let mut seen = self.sees(&o, nx, ny, k);
            let mut s = 0;
            while !seen && s <= 8 && (p.w > 0 || p.h > 0) {
                let (x, y) = if p.w >= p.h { ((p.x * 8 + p.w * s) * ONE / 8, (p.y * 2 + p.h) * ONE / 2) }
                             else { ((p.x * 2 + p.w) * ONE / 2, (p.y * 8 + p.h * s) * ONE / 8) };
                seen = self.sees(&o, x, y, k);
                s += 1;
            }
            if seen { self.reveal(i, k); }
        }
    }
    fn sees(&self, o: &Obj, x: i64, y: i64, skip: usize) -> bool {
        let (dx, dy) = (x - o.x, y - o.y);
        let r = o.p.sense * ONE;
        let d2 = dx * dx + dy * dy;
        if d2 > r * r { return false; }
        let d = isqrt(d2);
        // Outside the cone? Anything it is touching still counts.
        if d > 2 * RADIUS * ONE && (dx * o.lx + dy * o.ly) / ONE < d * CONE_COS / ONE { return false; }
        self.sight(o.x, o.y, x, y, skip)
    }
    pub fn add(&mut self, l: Launch) {
        if self.n == MAX_OBJ { return; }
        let p = KINDS[l.kind % KINDS.len()];
        let s = l.speed.clamp(1, 50) * ONE / 10;
        self.objs[self.n] = Obj { p, kind: l.kind, x: l.x.clamp(RADIUS, W - RADIUS) * ONE, y: (H - RADIUS) * ONE,
            vx: s * sin(l.heading) / ONE, vy: -s * cos(l.heading) / ONE, energy: p.energy, release: l.release, battery: p.battery, pulses: p.pulses, ..IDLE };
        self.n += 1;
    }
    /// A walker starts on the street at `x` and follows the waypoints added after it.
    pub fn add_walker(&mut self, kind: usize, x: i64, release: u32, rule: Blocked) {
        if self.n == MAX_OBJ { return; }
        let p = KINDS[kind % KINDS.len()];
        self.objs[self.n] = Obj { p, kind, x: x.clamp(RADIUS, W - RADIUS) * ONE, y: (H - RADIUS) * ONE,
            energy: p.energy, release, walking: true, rule, battery: p.battery, pulses: p.pulses, ..IDLE };
        self.n += 1;
    }
    /// Appends a waypoint to the most recently added walker.
    pub fn waypoint(&mut self, x: i64, y: i64, wait: u32) {
        if self.n == 0 { return; }
        let o = &mut self.objs[self.n - 1];
        if !o.walking || o.n_wp == MAX_WP { return; }
        o.route[o.n_wp] = Waypoint { x: x.clamp(0, W), y: y.clamp(0, H), wait };
        o.n_wp += 1;
    }
    fn log(&mut self, ev: Ev, obj: usize, piece: i64, n: i64) {
        if self.n_ev < MAX_EVENTS {
            self.events[self.n_ev] = Event { tick: self.tick, ev, obj: obj as i32, piece: piece as i32, n: n as i32 };
            self.n_ev += 1;
        }
    }

    pub fn step(&mut self) {
        if self.done { return; }
        let mut moving = false;
        for i in 0..self.n {
            if self.objs[i].state == State::Waiting {
                moving = true;
                if self.tick >= self.objs[i].release { self.objs[i].state = State::Active; }
            }
            if self.objs[i].state != State::Active { continue; }
            if self.objs[i].p.battery > 0 {
                if self.objs[i].battery == 0 { self.lose(i, State::Flat, Ev::Flat, usize::MAX, 0); continue; }
                self.objs[i].battery -= 1;
            }
            if self.objs[i].walking { self.walk(i); }
            self.act(i);
            if self.tick.is_multiple_of(3) && self.objs[i].state == State::Active { self.scan(i); }
            if self.objs[i].state == State::Active && self.objs[i].pulses > 0 { self.emp(i); }
            let o = self.objs[i];
            // A walker holding at a waypoint is still busy, even though it isn't moving.
            if o.state == State::Active && (o.slow < 100 || (o.walking && o.wp < o.n_wp)) { moving = true; }
        }
        self.bump();
        self.world();
        self.tick += 1;
        if self.won || !moving || self.tick >= MAX_TICKS { self.done = true; }
    }

    /// A walker heads straight for its next waypoint at its walking speed. This is the
    /// player's instruction, not steering: it never chooses a way around anything.
    fn walk(&mut self, i: usize) {
        let mut o = self.objs[i];
        if o.wp >= o.n_wp { o.vx = 0; o.vy = 0; self.objs[i] = o; return; }
        let t = o.route[o.wp];
        let (dx, dy) = (t.x * ONE - o.x, t.y * ONE - o.y);
        let d = isqrt(dx * dx + dy * dy);
        let step = o.p.walk * ONE / 10;
        let mut ev = None;
        if d <= step {
            // Arrived: land on the point, hold for its wait, then take the next one.
            o.vx = dx; o.vy = dy;
            o.hold += 1;
            // Hovering at a point, the camera pans round.
            if o.hold > 1 { spin(&mut o); }
            if o.hold > t.wait { o.wp += 1; o.hold = 0; o.best = i64::MAX; o.stuck = 0; if o.wp == o.n_wp { ev = Some((Ev::Arrived, 0)); } }
        } else {
            o.vx = dx * step / d; o.vy = dy * step / d;
            o.lx = dx * ONE / d; o.ly = dy * ONE / d;
            if d < o.best - ONE / 2 { o.best = d; o.stuck = 0; } else { o.stuck += 1; }
            if o.stuck > STUCK {
                ev = Some((Ev::Blocked, o.rule as i64));
                o.wp = if o.rule == Blocked::Skip { o.wp + 1 } else { o.n_wp };
                o.best = i64::MAX; o.stuck = 0;
                if o.wp >= o.n_wp { o.vx = 0; o.vy = 0; }
            }
        }
        self.objs[i] = o;
        if let Some((e, n)) = ev { self.log(e, i, -1, n); }
    }

    /// Nothing steers: an object keeps its heading until something physical changes it.
    fn act(&mut self, i: usize) {
        let mut o = self.objs[i];
        if !o.walking {
            o.vx -= o.vx / o.p.glide; o.vy -= o.vy / o.p.glide;
            let sp = isqrt(o.vx * o.vx + o.vy * o.vy);
            if sp > 0 { o.lx = o.vx * ONE / sp; o.ly = o.vy * ONE / sp; }
        }
        let sp = isqrt(o.vx * o.vx + o.vy * o.vy);
        if sp > 5 * ONE { o.vx = o.vx * 5 * ONE / sp; o.vy = o.vy * 5 * ONE / sp; }
        o.slow = if sp < ONE / 5 { o.slow + 1 } else { 0 };
        o.x += o.vx; o.y += o.vy;
        self.objs[i] = o;

        for k in 0..MAX_PIECES {
            let p = self.pieces[k];
            let o = self.objs[i];
            match p.kind {
                PieceKind::Wall if p.up => self.collide(i, k),
                PieceKind::Floor => {
                    if !inside(&p, o.x, o.y) { continue; }
                    self.reveal(i, k);
                    if !p.up { self.lose(i, State::Fell, Ev::Fell, k, 0); return; }
                    // A floor carries the combined weight of every drone standing on it.
                    let load: i64 = (0..self.n).filter(|&j| self.objs[j].state == State::Active && inside(&p, self.objs[j].x, self.objs[j].y)).map(|j| self.objs[j].p.weight).sum();
                    if load > p.a {
                        self.pieces[k].up = false;
                        self.log(Ev::Collapse, i, k as i64, load);
                        self.lose(i, State::Fell, Ev::Fell, k, load);
                        return;
                    }
                }
                PieceKind::Core => {
                    let (dx, dy) = (p.x * ONE - o.x, p.y * ONE - o.y);
                    // Close enough and in sight: nothing captures the core through a wall.
                    if dx * dx + dy * dy < (45 * ONE) * (45 * ONE) && self.clear(o.x, o.y, p.x * ONE, p.y * ONE) {
                        self.reveal(i, k);
                        if !o.p.wins { continue; }
                        self.won = true;
                        self.lose(i, State::Core, Ev::Core, k, 0);
                        return;
                    }
                }
                _ => {}
            }
        }
        let o = self.objs[i];
        if o.x < 0 || o.x > W * ONE || o.y < 0 || o.y > H * ONE { 
            self.objs[i].state = State::Left; self.log(Ev::Left, i, -1, 0);
        }
    }
    fn lose(&mut self, i: usize, st: State, ev: Ev, k: usize, n: i64) { self.objs[i].state = st; self.log(ev, i, k as i64, n); }

    fn collide(&mut self, i: usize, k: usize) {
        let p = self.pieces[k];
        let mut o = self.objs[i];
        let (nx, ny) = nearest(&p, o.x, o.y);
        let (mut dx, mut dy) = (o.x - nx, o.y - ny);
        let mut d = isqrt(dx * dx + dy * dy);
        if d >= RADIUS * ONE { return; }
        if d == 0 { // centre inside the wall: push back the way it came
            dx = -o.vx; dy = -o.vy; d = isqrt(dx * dx + dy * dy).max(1);
            o.x += dx * 20 * ONE / d; o.y += dy * 20 * ONE / d;
        } else {
            o.x = nx + dx * RADIUS * ONE / d; o.y = ny + dy * RADIUS * ONE / d;
        }
        let into = -(o.vx * dx / d + o.vy * dy / d); // speed into the wall
        self.mark(i, k, 1 << seg_at(&p, nx, ny));
        if into > 0 {
            let impact = o.p.weight * into / ONE;
            if p.a > 0 && impact >= p.a {
                self.pieces[k].up = false;
                o.vx = o.vx * 3 / 4; o.vy = o.vy * 3 / 4;
                self.log(Ev::Break, i, k as i64, impact);
            } else {
                let back = into * (100 + o.p.bounce) / 100;
                o.vx += dx * back / d; o.vy += dy * back / d;
                if o.last_hit != k as i64 || self.tick > o.last_hit_tick + 90 { self.log(Ev::Hit, i, k as i64, impact); }
                o.last_hit = k as i64; o.last_hit_tick = self.tick;
            }
        }
        self.objs[i] = o;
    }

    /// Defences are interconnected pieces: plates move gates, sentries drain the hottest object.
    fn world(&mut self) {
        for k in 0..MAX_PIECES {
            let p = self.pieces[k];
            match p.kind {
                PieceKind::Plate if p.up => {
                    let (mut sum, mut last) = (0, 0);
                    for i in 0..self.n {
                        let o = self.objs[i];
                        if o.state == State::Active && inside(&p, o.x, o.y) { sum += o.p.weight; last = i; }
                    }
                    if sum >= p.a {
                        self.pieces[k].up = false;
                        // A forecast world may not hold the door (b < 0): then nothing moves.
                        let g = p.b as usize;
                        if g < MAX_PIECES { self.pieces[g].up = !self.pieces[g].up; }
                        self.reveal(last, k);
                        self.log(Ev::Plate, last, k as i64, sum);
                    }
                }
                PieceKind::Sentry if self.jam[k] > 0 => { self.jam[k] -= 1; }
                PieceKind::Sentry => {
                    let (mut hot, mut t) = (0, usize::MAX);
                    for i in 0..self.n {
                        let o = self.objs[i];
                        let (dx, dy) = (o.x - p.x * ONE, o.y - p.y * ONE);
                        if o.state == State::Active && o.energy > hot && dx * dx + dy * dy < p.a * p.a * ONE * ONE && self.clear(p.x * ONE, p.y * ONE, o.x, o.y) { hot = o.energy; t = i; }
                    }
                    if t != usize::MAX {
                        self.reveal(t, k);
                        if !self.objs[t].locked { self.objs[t].locked = true; self.log(Ev::Lock, t, k as i64, hot); }
                        self.objs[t].energy -= p.b;
                        if self.objs[t].energy <= 0 { self.objs[t].energy = 0; self.lose(t, State::Drained, Ev::Drained, k, 0); }
                    }
                }
                _ => {}
            }
        }
    }
    /// Fire the drone's EMP if an active sentry it can see is within EMP_TRIGGER.
    fn emp(&mut self, i: usize) {
        let o = self.objs[i];
        let within = |p: &Piece, r: i64| { let (dx, dy) = (p.x * ONE - o.x, p.y * ONE - o.y); dx * dx + dy * dy < (r * ONE) * (r * ONE) };
        let near = (0..MAX_PIECES).any(|k| { let p = self.pieces[k]; p.kind == PieceKind::Sentry && self.jam[k] == 0 && within(&p, EMP_TRIGGER) && self.clear(o.x, o.y, p.x * ONE, p.y * ONE) });
        if !near { return; }
        let mut hit = 0;
        for k in 0..MAX_PIECES {
            let p = self.pieces[k];
            if p.kind == PieceKind::Sentry && within(&p, EMP_REACH) && self.clear(o.x, o.y, p.x * ONE, p.y * ONE) { self.jam[k] = JAM; self.reveal(i, k); hit += 1; }
        }
        self.objs[i].pulses -= 1;
        self.log(Ev::Pulse, i, -1, hit);
    }
    /// Drones are solid: two that overlap are pushed apart equally, so none can share a spot
    /// (and stack their weight there). Exactly on top of each other, they part sideways.
    fn bump(&mut self) {
        let r = 2 * RADIUS * ONE;
        for i in 0..self.n {
            for j in i + 1..self.n {
                let (a, b) = (self.objs[i], self.objs[j]);
                if a.state != State::Active || b.state != State::Active { continue; }
                let (mut dx, mut dy) = (b.x - a.x, b.y - a.y);
                if dx.abs() >= r || dy.abs() >= r { continue; }
                let mut d = isqrt(dx * dx + dy * dy);
                if d >= r { continue; }
                if d == 0 { dx = ONE; dy = 0; d = ONE; }
                let push = (r - d) / 2 + 1;
                let (px, py) = (dx * push / d, dy * push / d);
                // Pushing never moves a drone out of the field: only its own movement can do that.
                let fit = |v: i64, hi: i64| v.clamp(RADIUS * ONE, (hi - RADIUS) * ONE);
                self.objs[i].x = fit(a.x - px, W); self.objs[i].y = fit(a.y - py, H);
                self.objs[j].x = fit(b.x + px, W); self.objs[j].y = fit(b.y + py, H);
            }
        }
    }
    /// Is there a line of sight?
    pub fn clear(&self, x0: i64, y0: i64, x1: i64, y1: i64) -> bool { self.sight(x0, y0, x1, y1, usize::MAX) }
    /// Line of sight, ignoring piece `skip` (the wall being looked at can't hide itself).
    fn sight(&self, x0: i64, y0: i64, x1: i64, y1: i64, skip: usize) -> bool {
        for (k, p) in self.pieces.iter().enumerate() {
            if k == skip || p.kind != PieceKind::Wall || !p.up { continue; }
            for s in 1..32 {
                if inside(p, x0 + (x1 - x0) * s / 32, y0 + (y1 - y0) * s / 32) { return false; }
            }
        }
        true
    }
}

/// Turn the camera by SPIN, keeping it a unit vector.
fn spin(o: &mut Obj) {
    let (c, s) = (cos(SPIN), sin(SPIN));
    let (x, y) = ((o.lx * c - o.ly * s) / ONE, (o.lx * s + o.ly * c) / ONE);
    let m = isqrt(x * x + y * y).max(1);
    o.lx = x * ONE / m; o.ly = y * ONE / m;
}
/// Middle of stretch `g` of a wall, along its long side.
fn seg_mid(p: &Piece, g: u32) -> (i64, i64) {
    let (s, g) = (SEGS as i64, g as i64);
    if p.w >= p.h { ((p.x * 2 * s + p.w * (2 * g + 1)) * ONE / (2 * s), (p.y * 2 + p.h) * ONE / 2) }
    else { ((p.x * 2 + p.w) * ONE / 2, (p.y * 2 * s + p.h * (2 * g + 1)) * ONE / (2 * s)) }
}
/// Which stretch of a wall a point lies against.
fn seg_at(p: &Piece, x: i64, y: i64) -> u32 {
    let s = SEGS as i64;
    let g = if p.w >= p.h { (x - p.x * ONE) * s / (p.w * ONE).max(1) } else { (y - p.y * ONE) * s / (p.h * ONE).max(1) };
    g.clamp(0, s - 1) as u32
}
fn nearest(p: &Piece, x: i64, y: i64) -> (i64, i64) { (x.clamp(p.x * ONE, (p.x + p.w) * ONE), y.clamp(p.y * ONE, (p.y + p.h) * ONE)) }
fn inside(p: &Piece, x: i64, y: i64) -> bool { x >= p.x * ONE && x <= (p.x + p.w) * ONE && y >= p.y * ONE && y <= (p.y + p.h) * ONE }
