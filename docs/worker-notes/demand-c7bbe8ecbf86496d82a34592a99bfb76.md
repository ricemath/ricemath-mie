I will inspect the existing lint refactor and reduce its added function count to the owner budget.
I will keep the task plan, arithmetic order, public API, and fixture contents unchanged.
I will check the three scoped Python tools, fixture integrity, and the declared project gate.
Folded three single-use helpers into their callers; focused Ruff, spec, fixture, and lint-baseline checks all pass. Next I will verify edge-case equivalence and run the project gate.
The gate passed clippy and the normal lint check, but its copy-based lint self-test hit the environment disk quota. The edge-case comparison also exposed a truncated git-show capture; I will compare only the affected function bodies and report the gate limitation.
