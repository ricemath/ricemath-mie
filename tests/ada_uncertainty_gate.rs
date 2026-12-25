//! Gate step, removal check and user page of the Ada uncertainty forms.
//!
//! Given the repository, the coverage step of `tools/gate.sh` exits 0. Given a copy of the Ada
//! specs with one form removed, the check exits 1 and names the function, and the gate step
//! stops with an error. Given the Ada specs, the user page names each function that has a form,
//! and the two examples of the page compile, run and print the output shown on the page.
//! Nothing here changes a file of the repository.

mod tool_present;
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[cfg(unix)]
use std::path::Path;
#[cfg(unix)]
use std::process::Output;
#[cfg(unix)]
fn step(args: &[&Path]) -> Output {
    let mut cmd = Command::new("bash");
    cmd.arg(root().join("tools/ada_coverage_step.sh"));
    if let [inc, ada] = args {
        cmd.arg("--include-dir").arg(inc).arg("--ada-dir").arg(ada);
    }
    cmd.output().unwrap()
}

/// Copy the Ada specs to a temporary directory and remove the form of `Henyey_Greenstein_Sample`.
fn broken_copy(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rm_adagate_{}_{}", tag, std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    for entry in fs::read_dir(root().join("ada/src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "ads") {
            fs::copy(&path, dir.join(path.file_name().unwrap())).unwrap();
        }
    }
    let spec = dir.join("ricemath_mie-sampling.ads");
    let text = fs::read_to_string(&spec).unwrap();
    let changed = text
        .replace("(G, U : Unc.Measured;", "(G, U : Real;")
        .replace("(G, U   : Unc.Measured;", "(G, U   : Real;");
    assert_ne!(text, changed, "the form to remove was not found");
    fs::write(&spec, changed).unwrap();
    dir
}

#[test]
#[cfg(unix)]
fn gate_runs_the_coverage_step_and_it_passes() {
    if !tool_present::tool_present("bash", "--version") {
        return;
    }
    let gate = fs::read_to_string(root().join("tools/gate.sh")).unwrap();
    assert!(gate.contains("bash tools/ada_coverage_step.sh"));
    let script = fs::read_to_string(root().join("tools/ada_coverage_step.sh")).unwrap();
    assert!(script.contains("ada_uncertainty_coverage.py\" --check"));
    let out = step(&[]);
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn removal_of_one_form_fails_the_check() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let dir = broken_copy("check");
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/ada_uncertainty_coverage.py"))
        .arg("--check")
        .arg("--include-dir")
        .arg(root().join("capi/include"))
        .arg("--ada-dir")
        .arg(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "henyey_greenstein_sample\n"
    );
}

#[test]
#[cfg(unix)]
fn a_failed_check_stops_the_gate_step() {
    if !tool_present::tool_present("bash", "--version") {
        return;
    }
    let dir = broken_copy("step");
    let inc = root().join("capi/include");
    let out = step(&[inc.as_path(), dir.as_path()]);
    assert_eq!(out.status.code(), Some(1));
    let all = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(all.contains("henyey_greenstein_sample"));
    assert!(!all.contains("GATE GREEN"));
}

/// Names of the Ada subprograms that have a parameter of type Measured in an `.ads` file.
fn ada_forms() -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(root().join("ada/src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "ads") {
            continue;
        }
        let text: String = fs::read_to_string(&path)
            .unwrap()
            .lines()
            .map(|l| l.split("--").next().unwrap())
            .collect::<Vec<_>>()
            .join("\n");
        for stmt in text.split(';') {
            let words: Vec<&str> = stmt.split_whitespace().collect();
            for (i, w) in words.iter().enumerate() {
                if (*w == "procedure" || *w == "function") && i + 1 < words.len() {
                    let rest = words[i..].join(" ");
                    if rest.contains(": Unc.Measured")
                        || rest.contains(": U.Measured")
                        || rest.contains(": Unc.Measured_Complex")
                        || rest.contains(": U.Measured_Complex")
                    {
                        names.insert(words[i + 1].to_string());
                    }
                }
            }
        }
    }
    names
}

#[test]
fn user_page_names_each_form() {
    let page = fs::read_to_string(root().join("docs/ada.md")).unwrap();
    let names = ada_forms();
    assert!(names.len() >= 15, "found only {names:?}");
    for n in &names {
        assert!(page.contains(&format!("`{n}`")), "docs/ada.md lacks {n}");
    }
}

#[test]
fn examples_of_the_page_run() {
    if !tool_present::tool_present("gprbuild", "--version") {
        return;
    }
    let obj = std::env::temp_dir().join(format!("rm_adaex_{}", std::process::id()));
    let build = Command::new("gprbuild")
        .args(["-P", "ada/examples/ricemath_mie_examples.gpr", "-p", "-q"])
        .env("RICEMATH_ADA_OBJ", &obj)
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let page = fs::read_to_string(root().join("docs/ada.md")).unwrap();
    for (prog, first) in [
        ("show_example", "q_ext = "),
        ("uncertain_example", "plain value = "),
    ] {
        let out = Command::new(obj.join("examples").join(prog))
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0));
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(text.starts_with(first));
        for line in text.lines() {
            assert!(page.contains(line), "docs/ada.md lacks the line: {line}");
        }
    }
}
