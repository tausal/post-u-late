//! Blueprints. Pure data: a defender-built layout will have the same form.
//! Only the outer shell is public; the attacker maps the rest with drones.
use crate::{Piece, PieceKind::*};
const fn wall(x: i64, y: i64, w: i64, h: i64, strength: i64) -> Piece { Piece { kind: Wall, x, y, w, h, a: strength, b: 0, up: true } }
const fn open_gate(x: i64, y: i64, w: i64, h: i64) -> Piece { Piece { kind: Wall, x, y, w, h, a: 0, b: 0, up: false } }
const fn floor(x: i64, y: i64, w: i64, h: i64, holds: i64) -> Piece { Piece { kind: Floor, x, y, w, h, a: holds, b: 0, up: true } }
const fn plate(x: i64, y: i64, w: i64, h: i64, needs: i64, gate: i64) -> Piece { Piece { kind: Plate, x, y, w, h, a: needs, b: gate, up: true } }
const fn sentry(x: i64, y: i64, range: i64, drain: i64) -> Piece { Piece { kind: Sentry, x, y, w: 0, h: 0, a: range, b: drain, up: true } }
const fn core(x: i64, y: i64) -> Piece { Piece { kind: Core, x, y, w: 0, h: 0, a: 110, b: 0, up: true } }

/// Index of the boiler-room door in `APARTMENT`; the bedroom plate opens it.
const BOILER_DOOR: i64 = 19;

/// The apartment. Objects launch from the street (below y = 1024).
/// Living room bottom left, kitchen bottom right, bedroom top left, hall and boiler room top right.
pub const APARTMENT: [Piece; 24] = [
    core(810, 170),
    // outer walls
    wall(0, 40, 1000, 24, 0),
    wall(0, 40, 24, 984, 0),
    wall(976, 40, 24, 984, 0),
    // street side: two glass windows either side of an open front door
    wall(0, 1000, 120, 24, 0),
    wall(120, 1000, 100, 24, 14),
    wall(220, 1000, 200, 24, 0),
    open_gate(420, 1000, 100, 24),
    wall(520, 1000, 260, 24, 0),
    wall(780, 1000, 100, 24, 14),
    wall(880, 1000, 120, 24, 0),
    // living room | kitchen, with a doorway between
    wall(600, 584, 24, 176, 0),
    wall(600, 860, 24, 140, 0),
    // across the middle: bedroom doorway, a drywall partition, kitchen-to-hall doorway
    wall(24, 560, 180, 24, 0),
    wall(304, 560, 316, 24, 22),
    wall(620, 560, 140, 24, 0),
    wall(860, 560, 116, 24, 0),
    // bedroom | east side
    wall(600, 64, 24, 496, 0),
    // hall | boiler room, with a closed door in the middle
    wall(624, 300, 136, 24, 0),
    wall(760, 300, 100, 24, 0),
    wall(860, 300, 116, 24, 0),
    plate(120, 200, 200, 120, 3, BOILER_DOOR),
    floor(624, 380, 352, 110, 3),
    sentry(790, 780, 190, 10),
];

pub const LEVELS: [&[Piece]; 1] = [&APARTMENT];
/// Bit per piece that both players see from the start: pieces 1 to 10, the outer walls, windows and front door.
pub const PUBLIC: [u32; 1] = [0b111_1111_1110];
pub const NAMES: [&str; 1] = ["The apartment"];
