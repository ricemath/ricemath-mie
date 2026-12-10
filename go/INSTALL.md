# Install

## Requirements

- Go 1.24 or later (the `go` line of [go.mod](go.mod)).
- No C compiler.

## Install the module

```sh
go get ricemath.com/mie@latest
```

To use a fixed version, use `go get ricemath.com/mie@v0.1.1`.

Import the package:

```go
import "ricemath.com/mie"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/mie"
)

func main() {
	n, _ := mie.Terms(1.0)
	fmt.Println(mie.Version, n)
}
```

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the `go/` folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` while you have network access. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-mie
cd ricemath-mie/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## For maintainers

The folder `cgo` holds the package `miecgo`. It calls the Rust C library. Build the C library first. Then run `go test -tags ricemath_capi ./cgo/...`. Use the build tag `ricemath_capi`.
