//! Grows every surface in the game and packs it into `crates/render/surfaces`.
//!
//!     cargo run --release            all of them
//!     cargo run --release -- rock    only those named
//!     cargo run --release -- --sheet out.png [names]    a picture of them, lit from one side

#[path = "../../../crates/render/src/pack.rs"]
#[allow(dead_code)]
mod pack;
mod made;
mod skin;

use skin::Skin;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let sheet = args.iter().position(|a| a == "--sheet").map(|i| {
        args.remove(i);
        args.remove(i)
    });
    let all = made::all();
    let want: Vec<_> = all.iter().filter(|r| args.is_empty() || args.iter().any(|a| a == r.name)).collect();
    let dir = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../crates/render/surfaces"));
    std::fs::create_dir_all(&dir).unwrap();
    let next = AtomicUsize::new(0);
    let done: Vec<Mutex<Option<Skin>>> = want.iter().map(|_| Mutex::new(None)).collect();
    // Matsynth uses every core itself; two at a time keeps them all busy.
    std::thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(r) = want.get(i) else { break };
                    let t = std::time::Instant::now();
                    let mut k = (r.make)();
                    k.settle(r.mean);
                    let b = k.pack().write(r.fine * 0.72);
                    println!("{:10} {:4} KB, relief {:5.1} mm, {:.1} s", r.name, b.len() / 1024, k.relief() * 1000.0, t.elapsed().as_secs_f32());
                    std::fs::write(dir.join(format!("{}.spm", r.name)), &b).unwrap();
                    // Look at what the game will see, not at what went in.
                    *done[i].lock().unwrap() = Some(Skin::unpack(&pack::Surface::read(&b).unwrap()));
                }
            });
        }
    });
    if let Some(path) = sheet {
        let list: Vec<Skin> = done.into_iter().map(|m| m.into_inner().unwrap().unwrap()).collect();
        skin::sheet(&list, &path);
    }
}
