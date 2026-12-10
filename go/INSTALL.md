# Install teos10 for Go

## Requirements

- Go 1.24 or later (the `go` line of [go.mod](go.mod)).
- No C compiler. The package is pure Go.

## Install

Run this command in your module:

```sh
go get ricemath.com/teos10@latest
```

To use a fixed version, run this command:

```sh
go get ricemath.com/teos10@v0.1.1
```

Import the package with this line:

```go
import "ricemath.com/teos10"
```

## Check

Make this program and run it with `go run .`:

```go
package main

import (
	"fmt"

	"ricemath.com/teos10"
)

func main() {
	v, err := teos10.Gibbs[float64](0, 0, 0, 0.0, -2.0, 0.0)
	fmt.Println(v, err)
}
```

The output is `70.05995189... <nil>`.

## GOPROXY=direct

With GOPROXY=direct, use Go 1.25 or later. The ricemath.com go-import page names the `go/` folder of the repository. Go reads such a page from version 1.25.

## Offline builds

Run `go mod vendor` in your module while you have network access. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-teos10
cd ricemath-teos10/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## For maintainers

The folder `cgo/` holds the optional package `ricemath.com/teos10/cgo`. It calls the Rust C library. It needs a C compiler and the build tag `ricemath_capi`. See https://github.com/ricemath/ricemath-teos10/blob/HEAD/docs/go.md.
