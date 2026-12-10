# Contributing

The Go code is a port. Behaviour comes from the Rust crate and from `spec/` in the repository. A change starts there. Then change the Go code to match.

## Test

- In `go/`, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for all checks. The last line must be `GATE GREEN`.

## Format and lint

The gate runs `gofumpt -l`, `goimports -l`, `go vet`, `staticcheck` and `golangci-lint`. The settings of `golangci-lint` are in [.golangci.yml](.golangci.yml). The formatters must print nothing.

## Fixtures

The files in `go/testdata/fixtures` are copies of `tests/fixtures`. The gate checks this. Do not edit them by hand.

## Dependencies

The code uses the standard library only. Add no `require` line.

## Problems

Report problems at https://github.com/ricemath/ricemath-mie/issues.
