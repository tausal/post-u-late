//! Headless matches: how often does a random launch win, and with what?
use sim::*;
fn main() {
    let n: u32 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(20000);
    let mut r = 0x9E3779B97F4A7C15u64;
    let mut rnd = |m: u64| { r ^= r << 13; r ^= r >> 7; r ^= r << 17; r % m };
    let mut hash = 0u64;
    for lv in 0..levels::LEVELS.len() {
        let names = ["breacher", "recon", "runner", "anchor", "decoy", "emp"];
        println!("{}", levels::NAMES[lv]);
        for k in 0..KINDS.len() { // each type alone
            let mut w = 0;
            for _ in 0..n / 4 { let l = rl(&mut rnd, k); w += run(lv, &[l], &mut hash).0 as u32; }
            println!("  {:9} alone {:.2}%", names[k], 400.0 * w as f64 / n as f64);
        }
        let (mut w, mut by, mut ex) = (0, [0; 5], None);
        for _ in 0..n {
            let mut v = vec![]; let mut c = 0;
            loop { let k = rnd(KINDS.len() as u64) as usize; if c + KINDS[k].cost > 100 || v.len() == 6 { break; } c += KINDS[k].cost; v.push(rl(&mut rnd, k)); }
            let (won, who) = run(lv, &v, &mut hash);
            if won { w += 1; by[who] += 1; ex.get_or_insert(v); }
        }
        println!("  full random collection {:.2}%  winners {:?}", 100.0 * w as f64 / n as f64, by);
        if let Some(v) = ex { for l in v { print!("  [{} x{} h{} s{} t{}]", names[l.kind], l.x, l.heading / 2, l.speed, l.release); } println!(); }
    }
    println!("fingerprint {hash:016x}");
}
fn rl(rnd: &mut impl FnMut(u64) -> u64, kind: usize) -> Launch {
    Launch { kind, x: 20 + rnd(960) as i64, heading: rnd(241) as i64 - 120, speed: 5 + rnd(46) as i64, release: rnd(100) as u32 * 6 }
}
fn run(lv: usize, v: &[Launch], hash: &mut u64) -> (bool, usize) {
    let mut s = Sim::new(); s.load(lv, u32::MAX);
    for l in v { s.add(*l); }
    while !s.done { s.step(); }
    for o in &s.objs[..s.n] { *hash = (*hash ^ o.x as u64 ^ (o.y as u64) << 20).wrapping_mul(0x100000001b3); }
    let who = s.objs[..s.n].iter().find(|o| o.state == State::Core).map_or(0, |o| o.kind);
    (s.won, who)
}
