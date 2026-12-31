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

/// Covered market — Four aisles with crosscuts between stall rows.
pub const MARKET: [Piece; 19] = [
    core(845, 445),
    wall(0, 0, 1000, 20, 0),
    wall(0, 20, 20, 1080, 0),
    wall(980, 20, 20, 1080, 0),
    wall(0, 1100, 35, 20, 0),
    wall(185, 1100, 60, 20, 0),
    wall(365, 1100, 45, 20, 0),
    wall(555, 1100, 255, 20, 0),
    wall(965, 1100, 35, 20, 0),
    // Hidden interior
    wall(195, 750, 40, 350, 0),
    wall(375, 750, 25, 350, 0),
    wall(570, 790, 220, 240, 0),
    wall(95, 470, 140, 155, 0),
    wall(345, 470, 150, 155, 0),
    wall(605, 470, 135, 155, 0),
    wall(95, 175, 140, 160, 0),
    wall(345, 175, 150, 160, 0),
    wall(605, 175, 135, 160, 0),
    wall(855, 20, 125, 230, 0),
];

/// Municipal archive — Long stacks with a breakable shortcut to the records room.
pub const ARCHIVE: [Piece; 19] = [
    core(160, 245),
    wall(0, 0, 1000, 20, 0),
    wall(0, 20, 20, 1080, 0),
    wall(980, 20, 20, 1080, 0),
    wall(0, 1100, 50, 20, 0),
    wall(200, 1100, 200, 20, 0),
    wall(560, 1100, 240, 20, 0),
    wall(950, 1100, 50, 20, 0),
    // Hidden interior
    wall(225, 430, 50, 670, 0),
    wall(675, 620, 50, 480, 0),
    wall(405, 350, 50, 580, 0),
    wall(545, 350, 50, 580, 0),
    wall(20, 350, 95, 20, 0),
    wall(115, 350, 95, 20, 14),
    wall(210, 350, 65, 20, 0),
    wall(275, 20, 20, 160, 0),
    wall(405, 20, 190, 130, 0),
    wall(725, 315, 255, 45, 0),
    wall(725, 465, 145, 45, 0),
];

/// Old bathhouse — A ring of galleries around a central basin. The west plate opens a side door.
pub const BATHS: [Piece; 21] = [
    core(810, 500),
    wall(0, 0, 1000, 20, 0),
    wall(0, 20, 20, 1080, 0),
    wall(980, 20, 20, 1080, 0),
    wall(0, 1100, 50, 20, 0),
    wall(200, 1100, 200, 20, 0),
    wall(560, 1100, 240, 20, 0),
    wall(950, 1100, 50, 20, 0),
    // Hidden interior
    wall(260, 880, 25, 220, 0),
    wall(700, 880, 25, 220, 0),
    wall(310, 340, 365, 380, 0),
    wall(20, 795, 110, 24, 0),
    wall(230, 795, 540, 24, 0),
    wall(875, 795, 105, 24, 0),
    wall(20, 235, 225, 24, 0),
    wall(375, 235, 250, 24, 0),
    wall(755, 235, 225, 24, 0),
    wall(675, 585, 105, 22, 0),
    wall(780, 585, 105, 22, 0),
    wall(885, 585, 95, 22, 0),
    plate(80, 450, 115, 110, 3, 18),
];

/// Cinema 17 — Two screening rooms share a projection booth and a narrow service aisle.
pub const CINEMA: [Piece; 23] = [
    core(485, 100),
    wall(0, 0, 1000, 20, 0),
    wall(0, 20, 20, 1080, 0),
    wall(980, 20, 20, 1080, 0),
    wall(0, 1100, 50, 20, 0),
    wall(200, 1100, 200, 20, 0),
    wall(560, 1100, 240, 20, 0),
    wall(950, 1100, 50, 20, 0),
    // Hidden interior
    wall(250, 920, 25, 180, 0),
    wall(680, 920, 25, 180, 0),
    wall(20, 800, 155, 24, 0),
    wall(300, 800, 400, 24, 0),
    wall(825, 800, 155, 24, 0),
    wall(485, 220, 30, 580, 0),
    wall(145, 620, 250, 55, 0),
    wall(145, 455, 250, 55, 0),
    wall(145, 290, 250, 55, 0),
    wall(605, 620, 250, 55, 0),
    wall(605, 455, 250, 55, 0),
    wall(605, 290, 250, 55, 0),
    wall(20, 195, 180, 25, 0),
    wall(320, 195, 360, 25, 0),
    wall(800, 195, 180, 25, 0),
];

/// Bus depot — Staggered bays shield the approaches. A fragile inspection pit cuts across the middle.
pub const DEPOT: [Piece; 17] = [
    core(125, 625),
    wall(0, 0, 1000, 20, 0),
    wall(0, 20, 20, 1080, 0),
    wall(980, 20, 20, 1080, 0),
    wall(0, 1100, 45, 20, 0),
    wall(215, 1100, 165, 20, 0),
    wall(570, 1100, 225, 20, 0),
    wall(965, 1100, 35, 20, 0),
    // Hidden interior
    wall(225, 710, 120, 390, 0),
    wall(600, 640, 120, 460, 0),
    wall(20, 365, 200, 110, 0),
    wall(360, 230, 120, 370, 0),
    wall(605, 240, 235, 105, 0),
    wall(225, 20, 25, 185, 0),
    wall(720, 460, 260, 25, 0),
    wall(100, 725, 125, 30, 0),
    floor(345, 730, 255, 135, 3),
];

pub const LEVELS: [&[Piece]; 10] = [
    &APARTMENT, &STUDIO, &TWO_BED, &COURTYARD, &HOTEL, &MARKET, &ARCHIVE, &BATHS, &CINEMA, &DEPOT
];
// Every level must fit in the mapped pieces.
const _: () = { let mut i = 0; while i < LEVELS.len() { assert!(LEVELS[i].len() <= crate::MAPPED); i += 1; } };
/// Public exterior pieces only. Bit zero is reserved for the hidden core.
pub const PUBLIC: [u32; 10] = [
    0b11111111110, 0b111110, 0b111110, 0b111110, 0b111110, 0b111111110, 0b11111110, 0b11111110, 0b11111110, 0b11111110
];
pub const NAMES: [&str; 10] = ["The apartment", "Studio 04", "Two-bedroom flat", "Courtyard house", "Hotel wing", "Covered market", "Municipal archive", "Old bathhouse", "Cinema 17", "Bus depot"];
