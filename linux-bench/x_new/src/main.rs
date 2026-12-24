use pest::Parser;
use std::{hint::black_box, time::Instant};
fn best(secs: f64, mut f: impl FnMut() -> usize) -> (f64, usize) { let mut b = f64::MAX; let mut r = 0; let t0 = Instant::now(); let mut n = 0; while n < 3 || t0.elapsed().as_secs_f64() < secs { let t = Instant::now(); r = black_box(f()); b = b.min(t.elapsed().as_secs_f64()); n += 1; } (b * 1e6, r) }
macro_rules! run { ($m:ident, $p:ident, $rule:expr, $s:expr) => {{
    use pest_grammars::$m::*; let s: &str = $s;
    let (a, ha) = best(SECS.with(|v| *v), || $p::parse($rule, s).map(|p| p.count()).unwrap_or(0));
    let (b, hb) = best(SECS.with(|v| *v), || $p::parse($rule, s).map(|p| p.flatten().map(|q| q.as_span().end() ^ q.as_rule() as usize).fold(0usize, |x, y| x.wrapping_mul(31) ^ y)).unwrap_or(0));
    (a, b, ha ^ hb) }} }
thread_local!(static SECS: f64 = std::env::args().nth(1).unwrap().parse().unwrap());
fn main() { if std::env::var("PEST_ED").is_ok() { pest::set_error_detail(true); }
    for f in std::env::args().skip(2) {
        let s = std::fs::read_to_string(&f).unwrap(); let n = f.rsplit('/').next().unwrap();
        let (a, b, h) = if n.ends_with(".json") { run!(json, JsonParser, Rule::json, &s) } else if n.ends_with(".toml") { run!(toml, TomlParser, Rule::toml, &s) } else { run!(http, HttpParser, Rule::http, &s) };
        println!("{n}\t{a:.1}\t{b:.1}\t{h:x}");
    }
}
