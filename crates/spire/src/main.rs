// Without this Windows would open a black console behind the game.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod game;
mod oops;
mod pages;
mod shot;
mod sound;
mod store;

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

const HELP: &str = "\
spire                      play
spire --graphics=dx12      play, using DirectX 12 (or =vulkan)
spire shots <world> <folder> <WxH> [q0|q1|q2] name:area:x,y,z:yaw:pitch[:fov[:roll]] ...
spire weigh <world>        list where the triangles go
Worlds: lab, approach";

fn play() -> Result<(), String> {
    match store::Store::open(store::home()) {
        Ok(s) => {
            oops::start(Some(&s.dir));
            log::info!("The Spire {} on {}", env!("CARGO_PKG_VERSION"), std::env::consts::OS);
            app::run(s)
        }
        Err(e) => {
            oops::start(None);
            Err(e)
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let tool = args.first().is_some_and(|a| !a.starts_with("--graphics="));
    if !tool {
        if let Err(e) = play() {
            if !e.is_empty() {
                oops::tell("The Spire could not start", &e);
            }
            std::process::exit(1);
        }
        return;
    }
    oops::use_console();
    let r = match args[0].as_str() {
        "shots" => shot::run(&args[1..]),
        "weigh" => weigh(&args[1..]),
        "help" | "--help" | "-h" => {
            println!("{HELP}");
            Ok(())
        }
        other => Err(format!("\"{other}\" is not something this can do.\n\n{HELP}")),
    };
    if let Err(e) = r {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
