# Install

## Requirements

- Go 1.24 or newer (the `go` line of `go.mod`).
- No C compiler. The package uses the standard library only.

## Install the module

```sh
go get ricemath.com/nbody@latest
```

To fix a version, use `@v<version>`, for example:

```sh
go get ricemath.com/nbody@v0.1.1
```

Import the package with this line:

```go
import "ricemath.com/nbody"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/nbody"
)

func main() { fmt.Println(nbody.Version) }
```

## Direct access

With `GOPROXY=direct`, use Go 1.25 or newer. The go-import page of ricemath.com names the `go/` folder of the repository, which Go reads from version 1.25.

## Offline build

Run `go mod vendor` while you have network access. Then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-nbody
cd ricemath-nbody/go
go test ./...
```

The tests that need the files of the repository run only in a clone.

## Maintainers: cgo package

The folder `cgo/` holds the optional package `ricemath.com/nbody/cgo`. It builds only with a C compiler, `CGO_ENABLED=1` and the build tag `ricemath_capi`. Build the Rust static library first, as `docs/go.md` of the repository says.
