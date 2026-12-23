Plan: port Rust _u/_propagate of 17 in-scope fns to Go (physical, phase, rayleigh, efficiency AD) as new Go files using go/uncertain.go core; tests in go/.
- 2026-12-23T22:26:07Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-7bdebebffe4f4579aedb49f041b290f0.md.
Final: all 17 fns have U + Propagate; go test . green; tools/gate.sh could not be run (permission denied in this session).
