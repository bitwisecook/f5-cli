# F5 CLI

`f5-query` queries BIG-IP configuration files and archives, lints iRules,
explains captured traffic, and works with a BIG-IP through the managed
appliance adapter. It uses the [F5Q](https://github.com/bitwisecook/f5q-rs)
query language.

- [Manual](docs/manual.md)
- [Language grammar](https://github.com/bitwisecook/f5q-rs/blob/main/docs/references/f5_query/dsl.md)
- [Builtins](https://github.com/bitwisecook/f5q-rs/blob/main/docs/references/f5_query/builtins.md)

## Install

```sh
curl -fsSL https://github.com/bitwisecook/f5-cli/releases/latest/download/install.sh | sh
```

The installer names the command `f5`, and checks the download against the
release's `SHA256SUMS`. Run it with `--help` for its options, or set
`F5Q_VERSION` to choose a release. You can also download a binary for your
platform from the [releases](https://github.com/bitwisecook/f5-cli/releases).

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
