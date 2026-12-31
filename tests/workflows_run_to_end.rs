//! The release workflows run to their end: each program is installed, each `$LIB_` name is defined, and
//! the CPAN tag check accepts the right tags.
//!
//! The crate package has no `.github/` folder: the tests that read it pass with a message then.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn workflows_dir() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join(".github").is_dir() {
        eprintln!("skipped: .github/ is not in this package");
        return None;
    }
    let dir = root.join(".github/workflows");
    assert!(
        dir.is_dir(),
        ".github/ exists but .github/workflows is absent"
    );
    Some(dir)
}

/// Split a workflow into (job name, job text) pairs by the two-space keys under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if !line.is_empty() && !line.starts_with(' ') {
            in_jobs = false;
            continue;
        }
        let is_key =
            line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':');
        if is_key {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn lib_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let b = text.as_bytes();
    let mut i = 0;
    while let Some(p) = text[i..].find("LIB_") {
        let start = i + p;
        let mut end = start + 4;
        while end < b.len()
            && (b[end].is_ascii_uppercase() || b[end].is_ascii_digit() || b[end] == b'_')
        {
            end += 1;
        }
        let before_ok =
            start == 0 || !(b[start - 1].is_ascii_alphanumeric() || b[start - 1] == b'_');
        if before_ok && end > start + 4 {
            names.push(text[start..end].to_string());
        }
        i = end;
    }
    names
}

fn is_run_line(line: &str, word: &str) -> bool {
    let t = line.trim_start();
    !t.starts_with('#')
        && !t.starts_with("- name")
        && !t.contains("pip install")
        && t.split_whitespace().any(|w| w == word)
}

/// Problems of one workflow text; each problem is one line that names the fault.
fn problems(file: &str, text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for name in lib_names(text) {
        let defined = text
            .lines()
            .any(|l| l.trim_start().starts_with(&format!("{name}:")));
        let msg = format!("{file}: {name} is used and not defined");
        if !defined && !found.contains(&msg) {
            found.push(msg);
        }
    }
    for (job, body) in jobs(text) {
        let lines: Vec<&str> = body.lines().collect();
        let first = |word: &str| lines.iter().position(|l| is_run_line(l, word));
        if let Some(at) = first("cpanm") {
            let before = lines[..at].join("\n");
            if !before.contains("install -y cpanminus") {
                found.push(format!(
                    "{file}: job {job} calls cpanm and no earlier step installs it"
                ));
            }
            if !before.contains("PERL5LIB=") || !before.contains("GITHUB_ENV") {
                found.push(format!(
                    "{file}: job {job} calls cpanm and no earlier step sets PERL5LIB in GITHUB_ENV"
                ));
            }
        }
        if let Some(at) = first("pytest") {
            let before = lines[..at]
                .iter()
                .any(|l| l.contains("pip install") && l.contains("pytest"));
            if !before {
                found.push(format!(
                    "{file}: job {job} calls pytest and no earlier step installs it"
                ));
            }
        }
        let uses_java = ["javac", "java", "mvn"].iter().any(|w| first(w).is_some());
        if uses_java && !body.contains("actions/setup-java@") {
            found.push(format!(
                "{file}: job {job} calls java and has no setup-java step"
            ));
        }
    }
    found
}

#[test]
fn workflows_have_no_missing_program_or_name() {
    let Some(dir) = workflows_dir() else { return };
    let mut all = Vec::new();
    for entry in fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "yml") {
            let text = fs::read_to_string(&path).unwrap();
            all.extend(problems(
                &path.file_name().unwrap().to_string_lossy(),
                &text,
            ));
        }
    }
    assert!(all.is_empty(), "workflow faults:\n{}", all.join("\n"));
}

#[test]
fn undefined_lib_name_fails_and_is_named() {
    let text =
        "env:\n  LIB_A: x\njobs:\n  t:\n    steps:\n      - run: echo \"$LIB_A $LIB_MISSING\"\n";
    let p = problems("x.yml", text);
    assert_eq!(
        p,
        vec!["x.yml: LIB_MISSING is used and not defined".to_string()]
    );
}

#[test]
fn cpanm_without_install_fails() {
    let text = "jobs:\n  t:\n    steps:\n      - run: cpanm --notest Foo\n";
    let p = problems("x.yml", text);
    assert_eq!(p.len(), 2, "{p:?}");
}

#[test]
fn java_without_setup_fails() {
    let text = "jobs:\n  t:\n    steps:\n      - run: mvn test\n";
    assert_eq!(problems("x.yml", text).len(), 1);
}

/// The `run: |` text of the step named `name`.
fn step_run(text: &str, name: &str) -> String {
    let mut lines = text.lines();
    let key = format!("- name: {name}");
    assert!(lines.any(|l| l.trim() == key), "step is in the workflow");
    let mut out = String::new();
    let mut in_run = false;
    for l in lines {
        if l.trim_start().starts_with("- ") && !in_run {
            break;
        }
        if in_run {
            if !l.trim().is_empty() && !l.starts_with("          ") {
                break;
            }
            out.push_str(l.strip_prefix("          ").unwrap_or(""));
            out.push('\n');
        } else if l.trim() == "run: |" {
            in_run = true;
        }
    }
    out
}

fn run_tag_step(script: &str, tag: &str) -> bool {
    let dir = std::env::temp_dir().join(format!(
        "wf-tag-{}-{}",
        std::process::id(),
        tag.replace('/', "_")
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("dist")).unwrap();
    fs::write(dir.join("dist/Math-RiceMath-Mie-v0.2.0.tar.gz"), "").unwrap();
    // Stop before the MetaCPAN question: it needs the network.
    let cut = script.split("python3 -").next().unwrap();
    let status = Command::new("bash")
        .arg("-c")
        .arg(cut)
        .env("GITHUB_REF_NAME", tag)
        .current_dir(&dir)
        .output();
    let _ = fs::remove_dir_all(&dir);
    status
        .unwrap_or_else(|e| panic!("bash is needed for this test: {e}"))
        .status
        .success()
}

#[test]
fn cpan_tag_step_accepts_matching_tags_only() {
    let Some(dir) = workflows_dir() else { return };
    let text = fs::read_to_string(dir.join("cpan.yml")).unwrap();
    let script = step_run(&text, "Verify tag version and check MetaCPAN");
    assert!(
        script.contains("basename"),
        "the step must take the name with basename"
    );
    assert!(run_tag_step(&script, "v0.2.0"));
    assert!(run_tag_step(&script, "perl-v0.2.0"));
    assert!(!run_tag_step(&script, "v0.2.1"));
}
