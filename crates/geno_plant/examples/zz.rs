use geno_plant::*;
fn main() {
    let mut g = Genome::default();
    let mut end = 600;
    for a in std::env::args().skip(1) { let (k, v) = a.split_once('=').unwrap_or((&a, "")); if k == "steps" { end = v.parse().unwrap_or(600); } else if let Err(e) = g.set(k, v) { println!("{e}"); } }
    let mut p = Plant::seed(g);
    let mut told = 0;
    for s in 0..=end {
        p.step();
        if s % 10 != 0 { continue; }
        let t = &p.tissue;
        let mut seen = vec![false; t.len()];
        let mut parts = vec![];
        for i in 0..t.len() { if !seen[i] { seen[i]=true; let mut q=vec![i]; let mut n=0; while n<q.len() { let w=&t.walls[q[n]]; n+=1; for &j in &w.to[..w.len()] { if !seen[j as usize] { seen[j as usize]=true; q.push(j as usize);} } } parts.push((q.len(), i)); } }
        let mut far: Vec<(f32, usize)> = (0..t.len()).map(|i| { let w=&t.walls[i]; (w.to[..w.len()].iter().map(|&j| t.pos[j as usize].distance(t.pos[i])).fold(0.0, f32::max), i)}).collect();
        far.sort_by(|a,b| b.0.total_cmp(&a.0));
        if parts.len() > 1 || far[0].0 > 14.0 {
            told += 1;
            println!("{s} parts {} {:?}", parts.len(), &parts[..parts.len().min(5)]);
            for &(d,i) in &far[..4] { let c=&t.cells[i]; println!("   {i} far {d:.1} walls {} skin {} organ {} label {} age {:.2} vol {:.2} press {:.2} pos {:.0} rests {:?}", t.walls[i].len(), c.skin, c.organ, c.label, c.age, c.volume, c.press, t.pos[i], t.walls[i].rest[..t.walls[i].len()].iter().map(|r| (r.length()*10.0).round()/10.0).collect::<Vec<_>>()); }
            if told > 3 { return; }
        }
    }
}
