# Install

## Requirements

- Go 1.24 or later (the `go` line of [go.mod](go.mod)).
- No C compiler. The package is pure Go.

## Install

```sh
go get ricemath.com/quad@latest
```

For a fixed version, use `go get ricemath.com/quad@v0.1.1`.

Import the package with this line:

```go
import "ricemath.com/quad"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/quad"
)

func main() {
	fmt.Println(quad.Version)
}
```

## Direct download

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads that from 1.25.

## Offline builds

Run `go mod vendor` once. Then build with `go build -mod=vendor ./...`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-quad
cd ricemath-quad/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## Maintainers

The folder go/cgo holds the cgo package. Build it with the tag `ricemath_capi`. See the comment in go/cgo/doc.go.
