// The compiler source as one text, for what reads it without the `anu` command: every line `mod name;`
// of language/compiler.anu is replaced by the module in language/name.anu. build.rs, the tests and the
// benches include this file; scripts/bootstrap-self-hosted.sh does the same with awk.
#[allow(dead_code)] // a test that runs on one system only includes it on both
fn expanded_compiler(root: &std::path::Path) -> std::io::Result<(String, Vec<String>)> {
    let language = root.join("language");
    let mut source = String::new();
    let mut modules = Vec::new();
    for line in std::fs::read_to_string(language.join("compiler.anu"))?.lines() {
        match line.strip_prefix("mod ").and_then(|rest| rest.strip_suffix(';')) {
            Some(name) => {
                let module = std::fs::read_to_string(language.join(format!("{name}.anu")))?;
                source.push_str(&format!("mod {name} {{\n{}\n}}\n", module.trim_end()));
                modules.push(name.to_string());
            }
            None => {
                source.push_str(line);
                source.push('\n');
            }
        }
    }
    Ok((source, modules))
}
