//! Blind launch: the simulation.
//!
//! Every tick each object goes through the same three steps: sense, respond, act.
//! Today `respond` reads only the object's properties. An instruction part can
//! later supply the response instead, and nothing else here has to change.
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
pub const MAX_PIECES: usize = 24;
pub const MAX_EVENTS: usize = 200;
pub const RADIUS: i64 = 14;
/// Range within which walls push or pull.
const WALL_REACH: i64 = 130;

/// The inherent properties. An object type is nothing more than this data.
#[derive(Clone, Copy)]
pub struct Props {
    pub weight: i64,
    pub energy: i64,
    pub sense: i64,
    /// Attraction (+) or repulsion (-) towards heat, walls and other objects.
    pub heat: i64,
    pub wall: i64,
    pub kin: i64,
    pub cost: i64,
}
pub const KINDS: [Props; 5] = [
    // ram: heavy, senses almost nothing, never steers
    Props { weight: 9, energy: 500, sense: 60, heat: 0, wall: 0, kin: 0, cost: 30 },
    // scout: light, sees far, shies away from walls
    Props { weight: 1, energy: 1500, sense: 260, heat: 0, wall: -1, kin: 0, cost: 15 },
    // seeker: drawn to heat
    Props { weight: 2, energy: 1100, sense: 330, heat: 3, wall: 0, kin: 0, cost: 25 },
    // follower: drawn to other objects
    Props { weight: 3, energy: 1300, sense: 240, heat: 0, wall: 0, kin: 3, cost: 15 },
    // lure: a great deal of energy, so it glows
    Props { weight: 4, energy: 5000, sense: 90, heat: 0, wall: 0, kin: 0, cost: 20 },
];

#[derive(Clone, Copy, PartialEq)]
#[repr(i32)]
pub enum PieceKind { None = 0, Wall = 1, Floor = 2, Plate = 3, Heat = 4, Sentry = 5, Core = 6 }

/// `a`, `b` by kind. Wall: strength (0 = unbreakable). Floor: weight it holds.
/// Plate: weight needed, index of the wall it toggles. Heat/Core: heat given off.
/// Sentry: range, energy drained per tick.
/// `up` = standing/intact; a gate that starts open is a wall with `up: false`.
#[derive(Clone, Copy)]
pub struct Piece { pub kind: PieceKind, pub x: i64, pub y: i64, pub w: i64, pub h: i64, pub a: i64, pub b: i64, pub up: bool }
pub const NO_PIECE: Piece = Piece { kind: PieceKind::None, x: 0, y: 0, w: 0, h: 0, a: 0, b: 0, up: false };

#[derive(Clone, Copy, PartialEq)]
#[repr(i32)]
pub enum State { Waiting = 0, Active = 1, Fell = 2, Drained = 3, Left = 4, Core = 5 }

#[derive(Clone, Copy)]
pub struct Obj {
    pub p: Props, pub kind: usize,
    pub x: i64, pub y: i64, pub vx: i64, pub vy: i64,
    pub energy: i64, pub release: u32, pub state: State,
    pub slow: u32, last_hit: i64, last_hit_tick: u32, locked: bool,
}

#[derive(Clone, Copy, PartialEq)]
#[repr(i32)]
pub enum Ev { Reveal = 1, Hit = 2, Break = 3, Collapse = 4, Fell = 5, Plate = 6, Lock = 7, Drained = 8, Empty = 9, Left = 10, Core = 11 }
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
    /// Bit per piece the player has learned about.
    pub known: u32,
    pub events: [Event; MAX_EVENTS], pub n_ev: usize,
}

struct Senses { heat: (i64, i64), wall: (i64, i64), kin: (i64, i64) }

impl Sim {
    /// `exists` limits the world to some pieces. A preview passes only what the
    /// player already knows, so it cannot leak the rest.
    pub const fn new() -> Sim {
        let p = KINDS[0];
        Sim { tick: 0, done: false, won: false, n: 0, known: 0, n_ev: 0,
            objs: [Obj { p, kind: 0, x: 0, y: 0, vx: 0, vy: 0, energy: 0, release: 0, state: State::Waiting, slow: 0, last_hit: -1, last_hit_tick: 0, locked: false }; MAX_OBJ],
            pieces: [NO_PIECE; MAX_PIECES],
            events: [Event { tick: 0, ev: Ev::Reveal, obj: 0, piece: 0, n: 0 }; MAX_EVENTS] }
    }
    pub fn load(&mut self, level: usize, exists: u32, known: u32) {
        *self = Sim::new();
        self.known = known;
        for (i, p) in levels::LEVELS[level % levels::LEVELS.len()].iter().enumerate() {
            if exists >> i & 1 == 1 { self.pieces[i] = *p; }
        }
    }
    pub fn add(&mut self, l: Launch) {
        if self.n == MAX_OBJ { return; }
        let p = KINDS[l.kind % KINDS.len()];
        let s = l.speed.clamp(1, 50) * ONE / 10;
        self.objs[self.n] = Obj { p, kind: l.kind, x: l.x.clamp(RADIUS, W - RADIUS) * ONE, y: (H - RADIUS) * ONE,
            vx: s * sin(l.heading) / ONE, vy: -s * cos(l.heading) / ONE,
            energy: p.energy, release: l.release, state: State::Waiting, slow: 0, last_hit: -1, last_hit_tick: 0, locked: false };
        self.n += 1;
    }
    fn log(&mut self, ev: Ev, obj: usize, piece: i64, n: i64) {
        if self.n_ev < MAX_EVENTS {
            self.events[self.n_ev] = Event { tick: self.tick, ev, obj: obj as i32, piece: piece as i32, n: n as i32 };
            self.n_ev += 1;
        }
    }
    fn reveal(&mut self, i: usize, piece: usize) {
        if self.known >> piece & 1 == 0 { self.known |= 1 << piece; self.log(Ev::Reveal, i, piece as i64, 0); }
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
            let s = self.sense(i);
            let force = respond(&self.objs[i], &s);
            self.act(i, force);
            if self.objs[i].state == State::Active && self.objs[i].slow < 100 { moving = true; }
        }
        self.world();
        self.tick += 1;
        if self.won || !moving || self.tick >= MAX_TICKS { self.done = true; }
    }

    /// An object only ever learns what lies within its own sensing range.
    fn sense(&mut self, i: usize) -> Senses {
        let o = self.objs[i];
        let mut s = Senses { heat: (0, 0), wall: (0, 0), kin: (0, 0) };
        if o.energy <= 0 { return s; }
        let mut best_wall = i64::MAX;
        for k in 0..MAX_PIECES {
            let p = self.pieces[k];
            if p.kind == PieceKind::None { continue; }
            let (nx, ny) = nearest(&p, o.x, o.y);
            let (dx, dy) = (nx - o.x, ny - o.y);
            let d = isqrt(dx * dx + dy * dy);
            if d > o.p.sense * ONE { continue; }
            self.reveal(i, k);
            match p.kind {
                PieceKind::Heat | PieceKind::Core => {
                    let f = pull(dx, dy, d, o.p.sense * ONE);
                    s.heat.0 += f.0 * p.a / 100; s.heat.1 += f.1 * p.a / 100;
                }
                PieceKind::Wall if p.up && d < best_wall => {
                    best_wall = d;
                    s.wall = pull(dx, dy, d, WALL_REACH.min(o.p.sense) * ONE);
                }
                _ => {}
            }
        }
        let mut best = i64::MAX;
        for j in 0..self.n {
            let q = self.objs[j];
            if j == i || q.state != State::Active { continue; }
            let (dx, dy) = (q.x - o.x, q.y - o.y);
            let d = isqrt(dx * dx + dy * dy);
            if d > o.p.sense * ONE || d == 0 { continue; }
            // energy is heat: every charged object glows
            let g = q.energy.max(0) / 30;
            let f = pull(dx, dy, d, o.p.sense * ONE);
            s.heat.0 += f.0 * g / 100; s.heat.1 += f.1 * g / 100;
            if d < best {
                best = d;
                s.kin = if d > 45 * ONE { f } else { (0, 0) };
            }
        }
        s
    }

    fn act(&mut self, i: usize, f: (i64, i64)) {
        let mut o = self.objs[i];
        let w = o.p.weight;
        if o.energy > 0 {
            o.vx += f.0 / w; o.vy += f.1 / w;
            o.energy -= 1 + isqrt(f.0 * f.0 + f.1 * f.1) / 200;
            if o.energy <= 0 { o.energy = 0; self.log(Ev::Empty, i, -1, 0); }
        }
        // drag: light things slow down sooner
        o.vx -= o.vx / (230 + 60 * w); o.vy -= o.vy / (230 + 60 * w);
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
                    if w > p.a {
                        self.pieces[k].up = false;
                        self.log(Ev::Collapse, i, k as i64, w);
                        self.lose(i, State::Fell, Ev::Fell, k, w);
                        return;
                    }
                }
                PieceKind::Core => {
                    let (dx, dy) = (p.x * ONE - o.x, p.y * ONE - o.y);
                    if dx * dx + dy * dy < (45 * ONE) * (45 * ONE) {
                        self.reveal(i, k);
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
        self.reveal(i, k);
        if into > 0 {
            let impact = o.p.weight * into / ONE;
            if p.a > 0 && impact >= p.a {
                self.pieces[k].up = false;
                o.vx = o.vx * 3 / 4; o.vy = o.vy * 3 / 4;
                self.log(Ev::Break, i, k as i64, impact);
            } else {
                o.vx += dx * (into * 3 / 2) / d; o.vy += dy * (into * 3 / 2) / d;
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
                        let g = p.b as usize;
                        self.pieces[g].up = !self.pieces[g].up;
                        self.reveal(last, k);
                        self.reveal(last, g);
                        self.log(Ev::Plate, last, k as i64, sum);
                    }
                }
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
    /// Is there a line of sight?
    pub fn clear(&self, x0: i64, y0: i64, x1: i64, y1: i64) -> bool {
        for p in self.pieces.iter().filter(|p| p.kind == PieceKind::Wall && p.up) {
            for s in 1..32 {
                if inside(p, x0 + (x1 - x0) * s / 32, y0 + (y1 - y0) * s / 32) { return false; }
            }
        }
        true
    }
}

/// Properties decide the response. This is the slot an instruction part would fill.
fn respond(o: &Obj, s: &Senses) -> (i64, i64) {
    (o.p.heat * s.heat.0 + o.p.wall * s.wall.0 + o.p.kin * s.kin.0,
     o.p.heat * s.heat.1 + o.p.wall * s.wall.1 + o.p.kin * s.kin.1)
}
/// A pull towards (dx, dy) that fades to nothing at `range`.
fn pull(dx: i64, dy: i64, d: i64, range: i64) -> (i64, i64) {
    if d >= range || d == 0 { return (0, 0); }
    let m = 90 + 180 * (range - d) / range;
    (dx * m / d, dy * m / d)
}
fn nearest(p: &Piece, x: i64, y: i64) -> (i64, i64) { (x.clamp(p.x * ONE, (p.x + p.w) * ONE), y.clamp(p.y * ONE, (p.y + p.h) * ONE)) }
fn inside(p: &Piece, x: i64, y: i64) -> bool { x >= p.x * ONE && x <= (p.x + p.w) * ONE && y >= p.y * ONE && y <= (p.y + p.h) * ONE }
