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

// Four floor plans from the POST-U-LATE-Blueprints package. Bare buildings: walls and solid
// fixtures (counters, beds, the courtyard), no traps yet. Each one's outer shell is pieces 1 to 5.
/// Studio 04 — BATH, SLEEP, KITCHEN, LIVING
pub const STUDIO: [Piece; 14] = [
    core(720, 155),
    // outer shell: public
    wall(0, 0, 1000, 20, 0),
    wall(0, 20, 20, 1080, 0),
    wall(980, 20, 20, 1080, 0),
    wall(0, 1100, 300, 20, 0),
    wall(700, 1100, 300, 20, 0),
    // interior: mapped by drones
    wall(340, 20, 20, 160, 0),
    wall(340, 300, 20, 110, 0),
    wall(20, 410, 340, 20, 0),
    wall(20, 580, 100, 370, 0),
    wall(120, 860, 150, 90, 0),
    wall(530, 490, 300, 76, 0),
    wall(830, 490, 60, 190, 0),
    wall(770, 920, 210, 65, 0),
];
/// Two-bedroom flat — BED 1, BED 2, BATH, HALL, KITCHEN, LOUNGE
pub const TWO_BED: [Piece; 17] = [
    core(765, 165),
    // outer shell: public
    wall(0, 0, 1000, 20, 0),
    wall(0, 20, 20, 1080, 0),
    wall(980, 20, 20, 1080, 0),
    wall(0, 1100, 330, 20, 0),
    wall(660, 1100, 340, 20, 0),
    // interior: mapped by drones
    wall(485, 20, 20, 360, 0),
    wall(20, 380, 240, 20, 0),
    wall(390, 380, 260, 20, 0),
    wall(790, 380, 190, 20, 0),
    wall(310, 400, 20, 175, 0),
    wall(310, 700, 20, 100, 0),
    wall(20, 800, 310, 20, 0),
    wall(735, 400, 20, 245, 0),
    wall(735, 770, 20, 330, 0),
    wall(100, 975, 220, 50, 0),
    wall(805, 515, 175, 60, 0),
];
/// Courtyard house — DINING, PATIO, WEST, EAST, FOYER
pub const COURTYARD: [Piece; 19] = [
    core(510, 132),
    // outer shell: public
    wall(0, 0, 1000, 20, 0),
    wall(0, 20, 20, 1080, 0),
    wall(980, 20, 20, 1080, 0),
    wall(0, 1100, 170, 20, 0),
    wall(820, 1100, 180, 20, 0),
    // interior: mapped by drones
    wall(20, 310, 160, 20, 0),
    wall(330, 310, 350, 20, 0),
    wall(810, 310, 170, 20, 0),
    wall(330, 430, 350, 310, 0),
    wall(20, 840, 125, 20, 0),
    wall(295, 840, 410, 20, 0),
    wall(855, 840, 125, 20, 0),
    wall(380, 860, 20, 120, 0),
    wall(610, 860, 20, 120, 0),
    wall(140, 330, 20, 170, 0),
    wall(850, 620, 20, 220, 0),
    wall(110, 150, 95, 55, 0),
    wall(785, 150, 95, 55, 0),
];
/// Hotel wing — 201, 202, 203, 204, HALL, LOBBY
pub const HOTEL: [Piece; 20] = [
    core(220, 150),
    // outer shell: public
    wall(0, 0, 1000, 20, 0),
    wall(0, 20, 20, 1080, 0),
    wall(980, 20, 20, 1080, 0),
    wall(0, 1100, 330, 20, 0),
    wall(660, 1100, 340, 20, 0),
    // interior: mapped by drones
    wall(335, 20, 20, 185, 0),
    wall(335, 335, 20, 190, 0),
    wall(335, 645, 20, 245, 0),
    wall(645, 20, 20, 105, 0),
    wall(645, 245, 20, 290, 0),
    wall(645, 655, 20, 235, 0),
    wall(20, 420, 315, 20, 0),
    wall(665, 420, 315, 20, 0),
    wall(20, 870, 315, 20, 0),
    wall(665, 870, 315, 20, 0),
    wall(45, 470, 190, 85, 0),
    wall(780, 735, 200, 75, 0),
    wall(620, 975, 255, 55, 0),
    wall(785, 300, 195, 70, 0),
];

pub const LEVELS: [&[Piece]; 5] = [&APARTMENT, &STUDIO, &TWO_BED, &COURTYARD, &HOTEL];
// Every level must fit in the mapped pieces.
const _: () = { let mut i = 0; while i < LEVELS.len() { assert!(LEVELS[i].len() <= crate::MAPPED); i += 1; } };
/// Bit per piece that both players see from the start: the outer shell. Apartment: pieces 1 to 10 (walls, windows, front door). Floor plans: pieces 1 to 5.
pub const PUBLIC: [u32; 5] = [0b111_1111_1110, 0b11_1110, 0b11_1110, 0b11_1110, 0b11_1110];
pub const NAMES: [&str; 5] = ["The apartment", "Studio 04", "Two-bedroom flat", "Courtyard house", "Hotel wing"];
