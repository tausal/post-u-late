//! Blind launch: the simulation.
//!
//! Everything here is public: both players see the whole blueprint, and objects
//! move by their physical properties alone (weight, bounce, glide). Once both
//! players have chosen, the outcome is fixed. The only unknown is the other player.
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
pub const MAX_PIECES: usize = 32;
pub const MAX_EVENTS: usize = 200;
pub const RADIUS: i64 = 14;
/// Most waypoints one route can hold.
pub const MAX_WP: usize = 12;
/// Ticks without getting closer to the next waypoint before a walker counts as blocked.
const STUCK: u32 = 45;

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
    pub cost: i64,
}
pub const KINDS: [Props; 5] = [
    // ram: heavy, hardly bounces
    Props { weight: 9, bounce: 20, glide: 700, energy: 600, walk: 26, cost: 30 },
    // ball: light and lively
    Props { weight: 1, bounce: 90, glide: 600, energy: 400, walk: 30, cost: 10 },
    // dart: glides a long way
    Props { weight: 2, bounce: 40, glide: 1600, energy: 400, walk: 40, cost: 20 },
    // block: heavy enough for most plates, stops quickly
    Props { weight: 4, bounce: 25, glide: 250, energy: 800, walk: 22, cost: 15 },
    // flare: burns hot, so sentries go for it first
    Props { weight: 2, bounce: 60, glide: 500, energy: 5000, walk: 30, cost: 20 },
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
pub enum State { Waiting = 0, Active = 1, Fell = 2, Drained = 3, Left = 4, Core = 5 }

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
}
const IDLE: Obj = Obj { p: KINDS[0], kind: 0, x: 0, y: 0, vx: 0, vy: 0, energy: 0, release: 0, state: State::Waiting, slow: 0, last_hit: -1, last_hit_tick: 0, locked: false,
    walking: false, rule: Blocked::Stop, route: [NO_WP; MAX_WP], n_wp: 0, wp: 0, hold: 0, best: i64::MAX, stuck: 0 };

#[derive(Clone, Copy, PartialEq)]
#[repr(i32)]
/// `Blocked`: `n` is the rule applied (0 stop, 1 skip ahead). `Arrived`: finished its route.
pub enum Ev { Hit = 2, Break = 3, Collapse = 4, Fell = 5, Plate = 6, Lock = 7, Drained = 8, Left = 10, Core = 11, Blocked = 12, Arrived = 13 }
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
    pub events: [Event; MAX_EVENTS], pub n_ev: usize,
}

impl Sim {
    pub const fn new() -> Sim {
        Sim { tick: 0, done: false, won: false, n: 0, n_ev: 0,
            objs: [IDLE; MAX_OBJ],
            pieces: [NO_PIECE; MAX_PIECES],
            events: [Event { tick: 0, ev: Ev::Hit, obj: 0, piece: 0, n: 0 }; MAX_EVENTS] }
    }
    pub fn load(&mut self, level: usize) {
        *self = Sim::new();
        for (i, p) in levels::LEVELS[level % levels::LEVELS.len()].iter().enumerate() { self.pieces[i] = *p; }
    }
    pub fn add(&mut self, l: Launch) {
        if self.n == MAX_OBJ { return; }
        let p = KINDS[l.kind % KINDS.len()];
        let s = l.speed.clamp(1, 50) * ONE / 10;
        self.objs[self.n] = Obj { p, kind: l.kind, x: l.x.clamp(RADIUS, W - RADIUS) * ONE, y: (H - RADIUS) * ONE,
            vx: s * sin(l.heading) / ONE, vy: -s * cos(l.heading) / ONE, energy: p.energy, release: l.release, ..IDLE };
        self.n += 1;
    }
    /// A walker starts on the street at `x` and follows the waypoints added after it.
    pub fn add_walker(&mut self, kind: usize, x: i64, release: u32, rule: Blocked) {
        if self.n == MAX_OBJ { return; }
        let p = KINDS[kind % KINDS.len()];
        self.objs[self.n] = Obj { p, kind, x: x.clamp(RADIUS, W - RADIUS) * ONE, y: (H - RADIUS) * ONE,
            energy: p.energy, release, walking: true, rule, ..IDLE };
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
            if self.objs[i].walking { self.walk(i); }
            self.act(i);
            let o = self.objs[i];
            // A walker holding at a waypoint is still busy, even though it isn't moving.
            if o.state == State::Active && (o.slow < 100 || (o.walking && o.wp < o.n_wp)) { moving = true; }
        }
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
            if o.hold > t.wait { o.wp += 1; o.hold = 0; o.best = i64::MAX; o.stuck = 0; if o.wp == o.n_wp { ev = Some((Ev::Arrived, 0)); } }
        } else {
            o.vx = dx * step / d; o.vy = dy * step / d;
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
        let w = o.p.weight;
        if !o.walking { o.vx -= o.vx / o.p.glide; o.vy -= o.vy / o.p.glide; }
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
                        let g = p.b as usize;
                        self.pieces[g].up = !self.pieces[g].up;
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

fn nearest(p: &Piece, x: i64, y: i64) -> (i64, i64) { (x.clamp(p.x * ONE, (p.x + p.w) * ONE), y.clamp(p.y * ONE, (p.y + p.h) * ONE)) }
fn inside(p: &Piece, x: i64, y: i64) -> bool { x >= p.x * ONE && x <= (p.x + p.w) * ONE && y >= p.y * ONE && y <= (p.y + p.h) * ONE }
