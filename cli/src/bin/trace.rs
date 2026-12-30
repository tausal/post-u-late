//! Prints launches with their exact outcome, so another build (WASM) can be checked against this one.
use sim::*;
fn main() {
    let mut r = 0x1234567u64;
    let mut rnd = |m: u64| { r ^= r << 13; r ^= r >> 7; r ^= r << 17; r % m };
    for i in 0..1000 {
        let lv = i % levels::LEVELS.len();
        let mut s = Sim::new(); s.load(lv, u32::MAX, 0);
        print!("{lv}");
        for _ in 0..4 {
            let l = Launch { kind: rnd(5) as usize, x: 20 + rnd(960) as i64, heading: rnd(241) as i64 - 120, speed: 5 + rnd(46) as i64, release: rnd(100) as u32 * 6 };
            print!(",{},{},{},{},{}", l.kind, l.x, l.heading, l.speed, l.release); s.add(l);
        }
        while !s.done { s.step(); }
        print!("|{},{},{}", s.tick, s.known, s.n_ev);
        for o in &s.objs[..s.n] { print!(",{},{},{}", o.x * 10 / ONE, o.y * 10 / ONE, o.energy); }
        println!();
    }
}
