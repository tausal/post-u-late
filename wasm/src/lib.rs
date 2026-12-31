//! A thin C-style surface over the simulation, so the page needs no glue code.
// no_std only for the browser build; native builds (workspace checks, rust-analyzer) use std.
#![cfg_attr(target_arch = "wasm32", no_std)]
use core::ptr::addr_of_mut;
use sim::{Blocked, Launch, Piece, PieceKind, Sim, MAX_EVENTS, MAX_OBJ, MAX_PIECES, ONE};
#[cfg(target_arch = "wasm32")]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { core::arch::wasm32::unreachable() }

/// Two worlds: 0 is the real run, 1 is the preview.
static mut S: [Sim; 2] = [Sim::new(), Sim::new()];
/// Per object: x, y (tenths), vx, vy (hundredths), energy, state, camera x, camera y (thousandths), battery.
static mut OBJ: [i32; MAX_OBJ * 9] = [0; MAX_OBJ * 9];
static mut PIECE: [i32; MAX_PIECES * 8] = [0; MAX_PIECES * 8];
static mut EV: [i32; MAX_EVENTS * 5] = [0; MAX_EVENTS * 5];
fn s(w: u32) -> &'static mut Sim { unsafe { &mut (*addr_of_mut!(S))[(w & 1) as usize] } }

/// `exists`: bit per piece to include. A forecast passes only what has been mapped.
#[no_mangle] pub extern "C" fn load(w: u32, level: u32, exists: u32) { s(w).load(level as usize, exists) }
/// Which stretches of piece `k` have been seen (bit per stretch; see `SEGS`).
#[no_mangle] pub extern "C" fn seen(w: u32, k: u32) -> u32 { s(w).seen.get(k as usize).copied().unwrap_or(0) }
/// Start an empty forecast world (mapping off), then add only what has been mapped with `put`.
#[no_mangle] pub extern "C" fn blank(w: u32) { s(w).blank() }
/// A building designed in the editor: start empty (mapping on), `put` its pieces, then `set_public` its shell.
#[no_mangle] pub extern "C" fn custom(w: u32) { s(w).custom() }
#[no_mangle] pub extern "C" fn set_public(w: u32, mask: u32) { s(w).public(mask) }
/// Carry damage over from an earlier run: whether piece `k` is still standing.
#[no_mangle] pub extern "C" fn set_up(w: u32, k: u32, up: u32) { s(w).set_up(k as usize, up != 0) }
/// Place one piece. `kind` as `PieceKind`; `b` < 0 for a plate whose door isn't mapped.
#[no_mangle] pub extern "C" fn put(w: u32, k: u32, kind: u32, x: i32, y: i32, pw: i32, ph: i32, a: i32, b: i32, up: u32) {
    let kind = match kind { 1 => PieceKind::Wall, 2 => PieceKind::Floor, 3 => PieceKind::Plate, 5 => PieceKind::Sentry, 6 => PieceKind::Core, _ => return };
    s(w).put(k as usize, Piece { kind, x: x as i64, y: y as i64, w: pw as i64, h: ph as i64, a: a as i64, b: b as i64, up: up != 0 })
}
/// Ticks sentry `k` stays jammed by an EMP (0 = firing).
#[no_mangle] pub extern "C" fn jam(w: u32, k: u32) -> u32 { s(w).jam.get(k as usize).copied().unwrap_or(0) }
/// Bit per piece the attacker has mapped so far.
#[no_mangle] pub extern "C" fn known(w: u32) -> u32 { s(w).known }
#[no_mangle] pub extern "C" fn add(w: u32, kind: u32, x: i32, heading: i32, speed: i32, release: u32) {
    s(w).add(Launch { kind: kind as usize, x: x as i64, heading: heading as i64, speed: speed as i64, release })
}
/// A walker follows the waypoints sent after it. `rule`: 0 stops when blocked, 1 skips to the next point.
#[no_mangle] pub extern "C" fn add_walker(w: u32, kind: u32, x: i32, release: u32, rule: u32) {
    s(w).add_walker(kind as usize, x as i64, release, if rule == 1 { Blocked::Skip } else { Blocked::Stop })
}
#[no_mangle] pub extern "C" fn waypoint(w: u32, x: i32, y: i32, wait: u32) { s(w).waypoint(x as i64, y as i64, wait) }
#[no_mangle] pub extern "C" fn step(w: u32) -> u32 { let m = s(w); m.step(); m.done as u32 | (m.won as u32) << 1 }
#[no_mangle] pub extern "C" fn tick(w: u32) -> u32 { s(w).tick }
#[no_mangle] pub extern "C" fn objects(w: u32) -> *const i32 {
    let m = s(w);
    let b = unsafe { &mut *addr_of_mut!(OBJ) };
    for (o, r) in m.objs.iter().zip(b.chunks_mut(9)) {
        r.copy_from_slice(&[(o.x * 10 / ONE) as i32, (o.y * 10 / ONE) as i32, (o.vx * 100 / ONE) as i32, (o.vy * 100 / ONE) as i32, o.energy as i32, o.state as i32, (o.lx * 1000 / ONE) as i32, (o.ly * 1000 / ONE) as i32, o.battery as i32]);
    }
    b.as_ptr()
}
/// Every piece in this world. The page draws only the ones that have been mapped.
#[no_mangle] pub extern "C" fn pieces(w: u32) -> *const i32 {
    let m = s(w);
    let b = unsafe { &mut *addr_of_mut!(PIECE) };
    for (p, r) in m.pieces.iter().zip(b.chunks_mut(8)) {
        r.copy_from_slice(&[p.kind as i32, p.x as i32, p.y as i32, p.w as i32, p.h as i32, p.a as i32, p.b as i32, p.up as i32]);
    }
    b.as_ptr()
}
#[no_mangle] pub extern "C" fn event_count(w: u32) -> u32 { s(w).n_ev as u32 }
#[no_mangle] pub extern "C" fn events(w: u32) -> *const i32 {
    let m = s(w);
    let b = unsafe { &mut *addr_of_mut!(EV) };
    for (e, r) in m.events[..m.n_ev].iter().zip(b.chunks_mut(5)) { r.copy_from_slice(&[e.tick as i32, e.ev as i32, e.obj, e.piece, e.n]); }
    b.as_ptr()
}
