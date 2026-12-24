# F5 CLI

`f5-query` queries BIG-IP configuration files and archives, lints iRules,
explains captured traffic, and works with a BIG-IP through the managed
appliance adapter. It uses the [F5Q](https://github.com/bitwisecook/f5q-rs)
query language.

- [Manual](docs/manual.md)
- [Language grammar](https://github.com/bitwisecook/f5q-rs/blob/main/docs/references/f5_query/dsl.md)
- [Builtins](https://github.com/bitwisecook/f5q-rs/blob/main/docs/references/f5_query/builtins.md)

## Install

This repository has no release yet. Until it does, install from the
[f5q-rs releases](https://github.com/bitwisecook/f5q-rs/releases). The
installer in `scripts/install/` ships with each release from here.

```sh
f5-query query '.ltm.pool | keys' bigip.conf
f5-query irule lint example.irule
```

## Build from source

Use Git with SHA-256 repository support and the Rust toolchain selected by
`rust-toolchain.toml`. The sync script puts the tcl-lsp revision in
`tcl-lsp.rev` in `.deps/`, with the BIG-IP repositories that tcl-lsp pins.
Every crate comes from that one set, so an update changes only `tcl-lsp.rev`
and `Cargo.lock`.

```sh
bash scripts/dev/sync-dependencies.sh
cargo build --locked --release -p f5q-cli
cargo test --locked
```

A `v*` tag builds and publishes the release. The release workflow can also
build the same matrix from a branch without publishing.

## Licence

The CLI uses the [MIT licence](LICENSE). Linked Tcl libraries keep their
AGPL-3.0-or-later licence.
