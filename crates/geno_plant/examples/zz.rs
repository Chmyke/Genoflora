use geno_plant::*;
fn main() {
    let mut base = Genome::default();
    let mut lines = String::new();
    std::io::Read::read_to_string(&mut std::io::stdin(), &mut lines).ok();
    let _ = base.set("depth", "14");
    for line in lines.lines() {
        let mut g = base;
        for a in line.split_whitespace() { let (k, v) = a.split_once('=').unwrap_or((a, "")); if let Err(e) = g.set(k, v) { println!("{e}"); } }
        let mut p = Plant::seed(g);
        print!("{line:60}");
        for s in 0..300 {
            signals::exchange(&mut p.tissue, &g);
            if [10, 30, 60, 100, 150, 200, 299].contains(&s) {
                let c = &p.tissue.cells;
                let n = |r: bool| c.iter().filter(|c| c.shoot == r && c.centre > 0.5).count();
                let y = c.iter().filter(|c| signals::young(c, &g) && c.shoot).count();
                let m = c.iter().filter(|c| c.shoot).map(|c| c.stem).fold(0.0, f32::max);
                print!(" {:4}/{:4} y{:4} {:.2}|", n(true), n(false), y, m);
            }
        }
        println!();
    }
}
