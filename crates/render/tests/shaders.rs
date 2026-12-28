//! What the shaders must not do, whatever it looks like on a good driver.

/// A small table kept inside a function is written to memory each time, dot by
/// dot. Microsoft's software driver (10.0.26100.33648, the one in Windows Server
/// 2025) reads past the end of a list of its own when it comes to such a write,
/// and what it makes of that is a matter of luck: nothing, a crash, or a picture
/// that is never finished. A `const` outside every function is not written to.
#[test]
fn no_shader_keeps_a_table() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/shaders");
    let mut seen = 0;
    for f in std::fs::read_dir(dir).unwrap() {
        let path = f.unwrap().path();
        seen += 1;
        for (n, line) in std::fs::read_to_string(&path).unwrap().lines().enumerate() {
            let code = line.split("//").next().unwrap().trim_start();
            let kept = code.starts_with("let ") || code.starts_with("var ") || code.starts_with("var<private>");
            assert!(!(kept && code.contains("array<")), "{}:{}: a table inside a function: {code}", path.display(), n + 1);
        }
    }
    assert!(seen >= 8, "the shaders have moved");
}
