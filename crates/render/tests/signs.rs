//! Carved and painted words fit the things they are written on.
use glam::Vec3;
use spire_render::renderer::layout_sign;
use spire_render::text::Fonts;
use spire_sim::bvh::Tri;
use spire_sim::{places, words};

#[test]
fn every_sign_fits_and_lies_on_its_stone() {
    let fonts = Fonts::new();
    let mut bad = vec![];
    let mut n = 0;
    for name in ["lab", "felling", "approach"] {
        let w = places::by_name(name).unwrap();
        for a in &w.areas {
            for s in &a.signs {
                n += 1;
                let mut missing = String::new();
                // Writing on something that moves is measured against that thing.
                let on: Option<Vec<Tri>> = s.on.map(|k| {
                    let m = &w.meshes[w.parts[k].mesh];
                    m.idx.chunks_exact(3).filter_map(|k| {
                        let [x, y, z] = [k[0], k[1], k[2]].map(|i| m.verts[i as usize].p());
                        Tri::new(x, y, z, 0, 0, false)
                    }).collect()
                });
                let near: Vec<Tri> = on.unwrap_or_else(|| a.pieces.iter().filter(|p| !p.solid && s.pose.p.cmpgt(p.lo - 0.3).all() && s.pose.p.cmplt(p.hi + 0.3).all()).flat_map(|p| {
                    a.mesh.idx[p.first as usize..(p.first + p.count) as usize].chunks_exact(3).filter_map(|k| {
                        let [x, y, z] = [k[0], k[1], k[2]].map(|i| a.mesh.verts[i as usize].p());
                        (x.distance(s.pose.p) < 3.0).then(|| Tri::new(x, y, z, 0, 0, false)).flatten()
                    }).collect::<Vec<_>>()
                }).collect());
                let (wide, tall) = layout_sign(s, &fonts, |c, _, _, _, _| {
                    if !fonts.has(c) {
                        missing.push(c);
                    }
                });
                let first = s.text.lines().next().unwrap_or("");
                let mut say = |m: String| bad.push(format!("{name}/{}: \"{first}\" {m}", a.name));
                // Ink darkens what it is on, or lightens it if it is above one.
                let shade = Vec3::from(s.ink).dot(Vec3::new(0.3, 0.6, 0.1));
                // What waits for a voice is drawn as light instead.
                if !s.sung && !(0.0..0.75).contains(&shade) && shade < 2.0 {
                    say(format!("is written in ink nobody could see ({shade:.2})"));
                }
                if !missing.is_empty() {
                    say(format!("uses letters the font lacks: {missing}"));
                }
                if wide > s.w + 0.001 || tall > s.h + 0.02 {
                    say(format!("is {wide:.2} x {tall:.2} m on a face of {:.2} x {:.2}", s.w, s.h));
                }
                // Every corner of the writing has stone right behind it, and none in front.
                for (x, y) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5), (0.0, 0.0)] {
                    let p = s.pose.point(Vec3::new(x * wide, y * tall * 0.92, 0.12));
                    let d = s.pose.dir(Vec3::NEG_Z);
                    let solid = if s.on.is_some() { None } else { a.bvh.ray(p, d, 0.30, true).map(|h| h.0) };
                    // What nobody can reach may be drawn without being solid.
                    let drawn = near.iter().filter_map(|t| t.ray(p, d, 0.30, true)).chain(solid).reduce(f32::min);
                    match drawn {
                        Some(d) if (0.085..0.16).contains(&d) => {}
                        Some(d) => say(format!("stands {:.3} m off its surface at {x},{y}", d - 0.12)),
                        None => say(format!("runs off the edge at {x},{y}")),
                    }
                }
            }
        }
    }
    assert!(n > 10, "only {n} signs were looked at");
    assert!(bad.is_empty(), "{} signs are wrong:\n  {}", bad.len(), bad.join("\n  "));
}

#[test]
fn every_document_can_be_set_in_type() {
    let fonts = Fonts::new();
    for d in words::DOCS {
        for c in d.text.chars().chain(d.title.chars()).filter(|c| *c != '\n') {
            assert!(fonts.has(c), "{}: no letter for \"{c}\"", d.id);
        }
    }
}
