# Tests of tools/bibliography.py

`tests/bibliography.rs` builds a small sample tree in the target temp folder (one module `m` with the public
functions `alpha` and `beta`), runs `--write` on it, and then breaks one thing at a time. Each break must make
`--check` exit 1 with the name of the fault. The sample files are written by the test; none is stored here.
