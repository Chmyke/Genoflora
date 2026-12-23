use geno_plant::*;
use glam::Vec3;
fn main() {
    let mut g = Genome::default();
    let _ = g.set("depth", "14");
    let mut end = 600;
    for a in std::env::args().skip(1) { let (k, v) = a.split_once('=').unwrap_or((&a, "")); if k == "steps" { end = v.parse().unwrap_or(600); } else if let Err(e) = g.set(k, v) { println!("{e}"); } }
    let mut p = Plant::seed(g);
    for s in 0..=end {
        if s >= 200 && s % 100 == 0 {
            let t = &p.tissue;
            for l in [3u32, 4, 5, 6, 7] {
                for skin in [true, false] {
                let v: Vec<usize> = (0..t.len()).filter(|&i| t.cells[i].label == l && t.cells[i].organ > 0.5 && t.cells[i].skin == skin).collect();
                if v.len() < 8 { continue; }
                let n = v.len() as f32;
                let m = |f: &dyn Fn(usize) -> f32| v.iter().map(|&i| f(i)).sum::<f32>() / n;
                let d = |f: &dyn Fn(usize) -> Vec3| v.iter().map(|&i| t.turn[i] * f(i)).sum::<Vec3>() / n;
                let (a, x) = (d(&|i| t.cells[i].along), d(&|i| t.cells[i].across));
                println!("{s} org{l} {} n{:4} vol {:5.2} age {:.2} glow {:.2} light {:.2} foot {:.2} |along| {:.2} |across| {:.2} face {:.2} press {:.2}", if skin {"skin"} else {"in  "}, v.len(), m(&|i| t.cells[i].volume), m(&|i| t.cells[i].age), m(&|i| t.cells[i].glow), m(&|i| t.cells[i].light), m(&|i| t.cells[i].foot), a.length(), x.length(), m(&|i| t.cells[i].face), m(&|i| t.cells[i].press));
                }
            }
        }
        p.step();
    }
}
