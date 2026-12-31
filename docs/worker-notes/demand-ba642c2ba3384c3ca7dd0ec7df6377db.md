Plan: add cargo fetch --locked (and pinned toolchain step copied from build job) before csharp/pack.sh in nuget.yml jobs that lack it; add a workflow check test under tests/ (Rust) that reads .github/workflows when present.
Edited nuget.yml package job (toolchain + cargo fetch); wrote tests/workflow_fetch_before_offline.rs; running focused test.
Focused tests 5/5 pass. Committing.
Formatted test file; amending commit.
