//! Hidden environments. Pure data: a player-built defence will have the same form.
use crate::{Piece, PieceKind::*};
const fn wall(x: i64, y: i64, w: i64, h: i64, strength: i64) -> Piece { Piece { kind: Wall, x, y, w, h, a: strength, b: 0, up: true } }
const fn open_gate(x: i64, y: i64, w: i64, h: i64) -> Piece { Piece { kind: Wall, x, y, w, h, a: 0, b: 0, up: false } }
const fn floor(x: i64, y: i64, w: i64, h: i64, holds: i64) -> Piece { Piece { kind: Floor, x, y, w, h, a: holds, b: 0, up: true } }
const fn plate(x: i64, y: i64, w: i64, h: i64, needs: i64, gate: i64) -> Piece { Piece { kind: Plate, x, y, w, h, a: needs, b: gate, up: true } }
const fn heat(x: i64, y: i64, power: i64) -> Piece { Piece { kind: Heat, x, y, w: 0, h: 0, a: power, b: 0, up: true } }
const fn sentry(x: i64, y: i64, range: i64, drain: i64) -> Piece { Piece { kind: Sentry, x, y, w: 0, h: 0, a: range, b: drain, up: true } }
const fn core(x: i64, y: i64) -> Piece { Piece { kind: Core, x, y, w: 0, h: 0, a: 110, b: 0, up: true } }

pub const LEVELS: [&[Piece]; 3] = [
    // The false hearth: heat on the left is a decoy; the right-hand passage cannot bear weight.
    &[
        core(790, 150),
        wall(0, 800, 600, 24, 28),
        floor(640, 720, 330, 110, 4),
        heat(170, 430, 170),
        wall(480, 330, 520, 24, 20),
        wall(480, 0, 24, 240, 0),
        wall(300, 560, 230, 24, 0),
    ],
    // The watchman: a sentry covers the middle and drains whatever burns brightest.
    &[
        core(500, 110),
        sentry(500, 520, 290, 12),
        wall(0, 760, 330, 24, 0),
        wall(670, 760, 330, 24, 0),
        wall(300, 260, 400, 24, 26),
        heat(90, 560, 140),
        floor(720, 240, 280, 130, 1),
        wall(276, 60, 24, 224, 0),
        wall(700, 60, 24, 224, 0),
    ],
    // The closing door: a scout may pass, but whoever steps on the plate shuts the way and opens another.
    &[
        core(180, 140),
        wall(0, 860, 400, 24, 0),
        wall(600, 860, 400, 24, 0),
        open_gate(400, 860, 200, 24),
        plate(380, 640, 240, 90, 3, 3),
        wall(0, 340, 340, 24, 0),
        plate(720, 420, 200, 160, 4, 5),
        heat(860, 200, 150),
        wall(340, 200, 24, 330, 30),
        sentry(560, 300, 170, 6),
    ],
];
pub const NAMES: [&str; 3] = ["The false hearth", "The watchman", "The closing door"];
