mod shot;

/// Where a place's triangles go.
fn weigh(args: &[String]) -> Result<(), String> {
    let name = args.first().ok_or("usage: spire weigh <world>")?;
    let w = spire_sim::places::by_name(name).ok_or_else(|| format!("no world called {name}"))?;
    for a in &w.areas {
        let mut by: std::collections::BTreeMap<&str, (u32, u32)> = Default::default();
        for p in &a.pieces {
            let e = by.entry(&p.name).or_default();
            e.0 += p.count / 3;
            e.1 += 1;
        }
        let mut v: Vec<_> = by.into_iter().collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.1.0));
        println!("{}: {} triangles in {} pieces", a.name, a.mesh.tris(), a.pieces.len());
        for (n, (t, c)) in v.iter().take(18) {
            println!("  {t:>8}  {n} x{c}");
        }
        for s in &a.scatter {
            println!("  {:>8}  {} (scattered) x{}", w.meshes[s.mesh].tris() * s.inst.len(), s.name, s.inst.len());
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let r = match args.first().map(|s| s.as_str()) {
        Some("shots") => shot::run(&args[1..]),
        Some("weigh") => weigh(&args[1..]),
        _ => Err("nothing to do yet".into()),
    };
    if let Err(e) = r {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
