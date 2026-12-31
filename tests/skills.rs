//! Every example of skills/ is run: an `anu` block is followed by what it prints or says.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn pages(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).expect("read skills folder") {
        let path = entry.expect("read skills entry").path();
        if path.is_dir() {
            pages(&path, found);
        } else if path.extension().is_some_and(|e| e == "md") {
            found.push(path);
        }
    }
}

// The fenced blocks of a page: language and text.
fn blocks(page: &str) -> Vec<(String, String)> {
    let mut all = Vec::new();
    let mut lines = page.lines();
    while let Some(line) = lines.next() {
        if let Some(language) = line.strip_prefix("```") {
            // A fence of four ticks only quotes a fence.
            if language.starts_with('`') {
                continue;
            }
            let mut text = String::new();
            for inner in lines.by_ref().take_while(|l| !l.starts_with("```")) {
                text.push_str(inner);
                text.push('\n');
            }
            all.push((language.to_owned(), text));
        }
    }
    all
}

#[test]
fn every_example_of_the_skills_does_what_it_says() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    pages(&root.join("skills"), &mut found);
    let work = std::env::temp_dir().join(format!("anu-skills-{}", std::process::id()));
    fs::create_dir_all(&work).expect("create a folder for the examples");
    let mut run = 0;
    let mut wrong = Vec::new();
    for path in found {
        let page = fs::read_to_string(&path)
            .expect("read a skill page")
            .replace('\r', "");
        let all = blocks(&page);
        for (i, (language, program)) in all.iter().enumerate() {
            if language != "anu" {
                continue;
            }
            run += 1;
            let file = work.join(format!("example{run}.anu"));
            fs::write(&file, program).expect("write an example");
            let output = Command::new(env!("CARGO_BIN_EXE_anu"))
                .arg("run")
                .arg(&file)
                .output()
                .expect("start anu");
            let out = String::from_utf8_lossy(&output.stdout).replace('\r', "");
            let err = String::from_utf8_lossy(&output.stderr).replace('\r', "");
            let right = match all.get(i + 1) {
                Some((kind, text)) if kind == "prints" => output.status.success() && out == *text,
                Some((kind, text)) if kind == "says" => {
                    !output.status.success() && format!("{out}{err}").contains(text.trim_end())
                }
                _ => false,
            };
            if !right {
                wrong.push(format!("{}, example {run}:\n{out}{err}", path.display()));
            }
        }
    }
    fs::remove_dir_all(&work).expect("remove the examples");
    assert!(run > 10, "only {run} examples were found");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
