//! Every job of a workflow that runs cargo offline (or runs `csharp/pack.sh`, which does) fetches the
//! locked dependencies in an earlier step. Without the fetch, a clean runner fails with
//! "no matching package named", as the `NuGet` run of 2026-12-31 did.
//!
//! The crate package has no `.github/` folder: the test that reads it passes with a message then.

use std::fs;
use std::path::{Path, PathBuf};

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

/// Returns the first problem found in one job, or None when the job is fine.
/// A job needs a fetch when one of its lines runs cargo with `--offline` or runs `csharp/pack.sh`.
/// The fetch must be a `cargo fetch` line that comes before the first such line.
fn job_problem(job: &str) -> Option<String> {
    let needs_fetch = |line: &str| {
        (line.contains("cargo") && line.contains("--offline")) || line.contains("csharp/pack.sh")
    };
    let first_use = job.lines().position(needs_fetch)?;
    let fetch = job.lines().position(|l| l.contains("cargo fetch"));
    match fetch {
        Some(f) if f < first_use => None,
        _ => Some(format!(
            "offline use at job line {} has no earlier `cargo fetch`",
            first_use + 1
        )),
    }
}

fn workflow_problems(name: &str, text: &str) -> Vec<String> {
    jobs(text)
        .into_iter()
        .filter_map(|(job, body)| job_problem(&body).map(|p| format!("{name} job {job}: {p}")))
        .collect()
}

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

#[test]
fn a_job_with_an_offline_cargo_call_and_no_fetch_fails() {
    let job = "    steps:\n      - run: cargo build --offline --locked\n";
    assert!(job_problem(job).is_some());
}

#[test]
fn a_job_that_packs_without_a_fetch_fails() {
    let job = "    steps:\n      - run: bash csharp/pack.sh target/csharp/native\n";
    assert!(job_problem(job).is_some());
}

#[test]
fn a_fetch_before_the_offline_call_passes() {
    let job = "    steps:\n      - run: cargo fetch --locked\n      - run: cargo build --offline\n";
    assert!(job_problem(job).is_none());
}

#[test]
fn a_fetch_after_the_offline_call_fails() {
    let job = "    steps:\n      - run: cargo build --offline\n      - run: cargo fetch --locked\n";
    assert!(job_problem(job).is_some());
}

#[test]
fn every_workflow_job_that_runs_offline_fetches_first() {
    let Some(dir) = workflows_dir() else { return };
    let mut problems = Vec::new();
    let mut checked = 0;
    let entries = fs::read_dir(&dir).unwrap_or_else(|e| panic!("read workflows: {e}"));
    for entry in entries {
        let path = entry
            .unwrap_or_else(|e| panic!("workflow entry: {e}"))
            .path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        checked += 1;
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read workflow: {e}"));
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        problems.extend(workflow_problems(&name, &text));
    }
    assert!(checked > 0, "no workflow files found");
    assert!(
        problems.is_empty(),
        "jobs without a fetch step: {problems:#?}"
    );
}
