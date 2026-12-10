# Contributing

## Behaviour

The Go code is a port. The behaviour comes from the Rust crate and from `spec/` in the repository. A change starts there.

## Tests

Run `go test ./...` in this folder. Run `tools/gate.sh` in the repository root for everything. The last line of a good run is `GATE GREEN`.

## Format and lint

`tools/gate.sh` runs gofumpt, goimports, go vet, staticcheck and golangci-lint with `.golangci.yml` of this folder. It also runs `go test -race` and the cross builds.

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures`. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-nbody/issues.
