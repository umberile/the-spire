//! How long a shader may get.

use wgpu::naga::{Block, Function, Handle, Statement, front::wgsl};

/// Everything a function is made of, with whatever it calls written out in
/// full at every call, which is how a graphics driver gets it.
fn length(f: &Function, of: &[usize]) -> usize {
    fn walk(b: &Block, called: &mut Vec<Handle<Function>>) -> usize {
        b.iter()
            .map(|s| {
                1 + match s {
                    Statement::Call { function, .. } => {
                        called.push(*function);
                        0
                    }
                    Statement::Block(b) => walk(b, called),
                    Statement::If { accept, reject, .. } => walk(accept, called) + walk(reject, called),
                    Statement::Switch { cases, .. } => cases.iter().map(|c| walk(&c.body, called)).sum(),
                    Statement::Loop { body, continuing, .. } => walk(body, called) + walk(continuing, called),
                    _ => 0,
                }
            })
            .sum()
    }
    let mut called = Vec::new();
    f.expressions.len() + walk(&f.body, &mut called) + called.iter().map(|h| of[h.index()]).sum::<usize>()
}

/// Windows' own software driver (10.0.26100.33648) numbers the parts of a
/// shader and has room for 4,096. It does not look whether that was enough:
/// past the end it reads whatever lies there, and the game crashed as it
/// started, or waited for ever for its first picture. Its highest number has
/// been between 0.27 and 0.33 of the count here, so this is as long as is
/// certainly safe. How it was measured is in DEVELOPMENT.md, "Known problems".
#[test]
fn no_shader_outgrows_the_software_driver() {
    const MOST: usize = 12_300;
    let m = wgsl::parse_str(&spire_render::renderer::world_shader()).unwrap();
    // A function can only call what stands before it in the list.
    let mut of = Vec::new();
    for (_, f) in m.functions.iter() {
        let l = length(f, &of);
        of.push(l);
    }
    let mut longest = 0;
    for e in &m.entry_points {
        let l = length(&e.function, &of);
        println!("{}: {l}", e.name);
        assert!(l <= MOST, "{} has grown to {l}, and {MOST} is the most: call what is long from fewer places", e.name);
        longest = longest.max(l);
    }
    // The counting itself is checked by the next test. This only says that it
    // was our world it counted.
    assert!(longest > 8_000, "this no longer counts what it did: {longest}");
}

/// The limit is only worth something while the counting is right, and a new
/// version of naga may list the parts of a shader in another way. So here is a
/// small one that had its parts counted by hand.
#[test]
fn the_length_is_counted_as_it_was() {
    let count = |inside: &str| {
        let m = wgsl::parse_str(&format!("var<private> a: f32;\nfn add() {{ a = a + 1.0; }}\n@compute @workgroup_size(1) fn main() {{ {inside} }}")).unwrap();
        let mut of = Vec::new();
        for (_, f) in m.functions.iter() {
            of.push(length(f, &of));
        }
        (of[0], length(&m.entry_points[0].function, &of))
    };
    // `add` is nine, the end of `main` is one, and every call is one and nine more.
    assert_eq!(count(""), (9, 1));
    assert_eq!(count("add();"), (9, 11));
    assert_eq!(count("add(); add();"), (9, 21));
    // Every way through is counted, and not only the longest; a loop once.
    assert_eq!(count("if (a > 0.0) { add(); } else { add(); add(); }"), (9, 39));
    assert_eq!(count("switch i32(a) { case 1: { add(); } default: { add(); add(); } }"), (9, 37));
    assert_eq!(count("for (var i = 0; i < 4; i++) { add(); }"), (9, 27));
}

/// Where the length goes: every function with its own size, how many copies of
/// it there are once all calls are written out, and the two multiplied.
///
///     SPIRE_SHADER=fs_clip cargo test -p spire-render --test shaders where -- --nocapture
#[test]
fn where_the_length_goes() {
    let m = wgsl::parse_str(&spire_render::renderer::world_shader()).unwrap();
    fn calls(b: &Block, out: &mut Vec<Handle<Function>>) {
        for s in b.iter() {
            match s {
                Statement::Call { function, .. } => out.push(*function),
                Statement::Block(b) => calls(b, out),
                Statement::If { accept, reject, .. } => {
                    calls(accept, out);
                    calls(reject, out);
                }
                Statement::Switch { cases, .. } => cases.iter().for_each(|c| calls(&c.body, out)),
                Statement::Loop { body, continuing, .. } => {
                    calls(body, out);
                    calls(continuing, out);
                }
                _ => {}
            }
        }
    }
    let none = vec![0; m.functions.len()];
    let own: Vec<usize> = m.functions.iter().map(|(_, f)| length(f, &none)).collect();
    let mut full: Vec<usize> = Vec::new();
    for (_, f) in m.functions.iter() {
        full.push(length(f, &full));
    }
    let only = std::env::var("SPIRE_SHADER").ok();
    for e in &m.entry_points {
        let mut copies = vec![0usize; own.len()];
        let mut out = vec![];
        calls(&e.function.body, &mut out);
        out.iter().for_each(|h| copies[h.index()] += 1);
        for (h, f) in m.functions.iter().collect::<Vec<_>>().into_iter().rev() {
            let mut out = vec![];
            calls(&f.body, &mut out);
            let n = copies[h.index()];
            out.iter().for_each(|c| copies[c.index()] += n);
        }
        let all = length(&e.function, &full);
        let sum = length(&e.function, &none) + copies.iter().zip(&own).map(|(n, l)| n * l).sum::<usize>();
        assert_eq!(all, sum, "{}: the parts do not come to the whole", e.name);
        if only.as_ref().is_none_or(|o| *o != e.name) {
            continue;
        }
        println!("{}: {all}, of which its own {}", e.name, length(&e.function, &none));
        let mut by: Vec<_> = m.functions.iter().map(|(h, f)| (copies[h.index()] * own[h.index()], h, f)).filter(|x| x.0 > 0).collect();
        by.sort_by_key(|x| std::cmp::Reverse(x.0));
        for (t, h, f) in by {
            println!("{t:>6} {:>5.1}%  {:>3} x {:>5}  {} (with what it calls {})", t as f32 * 100.0 / all as f32, copies[h.index()], own[h.index()], f.name.as_deref().unwrap_or("?"), full[h.index()]);
        }
    }
}
