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
    assert!(longest > 10_000, "this no longer counts what it did: {longest}");
}
