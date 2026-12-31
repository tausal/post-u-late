//! Prints launches with their exact outcome, so another build (WASM) can be checked against this one.
//! Per object: kind, x, heading, speed, release, rule (-1 = ballistic), waypoint count, then x, y, wait per waypoint.
use sim::*;
fn main() {
    let mut r = 0x1234567u64;
    let mut rnd = |m: u64| { r ^= r << 13; r ^= r >> 7; r ^= r << 17; r % m };
    for i in 0..1000 {
        let lv = i % levels::LEVELS.len();
        let mut s = Sim::new(); s.load(lv, u32::MAX);
        print!("{lv}");
        for _ in 0..4 {
            let (kind, x, release) = (rnd(KINDS.len() as u64) as usize, 20 + rnd(960) as i64, rnd(100) as u32 * 6);
            if rnd(2) == 0 {
                let l = Launch { kind, x, heading: rnd(241) as i64 - 120, speed: 5 + rnd(46) as i64, release };
                print!(",{},{},{},{},{},-1,0", l.kind, l.x, l.heading, l.speed, l.release); s.add(l);
            } else {
                let (rule, n) = (rnd(2) as i64, rnd(7));
                s.add_walker(kind, x, release, if rule == 1 { Blocked::Skip } else { Blocked::Stop });
                print!(",{kind},{x},0,0,{release},{rule},{n}");
                for _ in 0..n {
                    let (wx, wy, wait) = (rnd(1000) as i64, rnd(1200) as i64, rnd(4) as u32 * 30);
                    print!(",{wx},{wy},{wait}"); s.waypoint(wx, wy, wait);
                }
            }
        }
        while !s.done { s.step(); }
        let segs = s.seen.iter().enumerate().fold(0u64, |h, (k, &m)| h ^ ((m as u64) << (k % 48)));
        print!("|{},{},{},{}", s.tick, s.known, segs, s.n_ev);
        for o in &s.objs[..s.n] { print!(",{},{},{}", o.x * 10 / ONE, o.y * 10 / ONE, o.energy); }
        println!();
    }
}
