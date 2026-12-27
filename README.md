# F5 CLI

`f5ctl` queries BIG-IP configuration files and archives, lints iRules,
explains captured traffic, and works with a BIG-IP through the managed
appliance adapter. It uses the [F5Q](https://github.com/bitwisecook/f5q-rs)
query language.

- [Manual](docs/manual.md)
- [Language grammar](https://github.com/bitwisecook/f5q-rs/blob/main/docs/references/f5_query/dsl.md)
- [Builtins](https://github.com/bitwisecook/f5q-rs/blob/main/docs/references/f5_query/builtins.md)

## Install

Install a build for your platform from the
[f5-cli releases](https://github.com/bitwisecook/f5-cli/releases).
The release installer puts `f5ctl` on your `PATH`.
Version 2.2.8 used the command name `f5` and the asset prefix `f5-query-`.

```sh
f5ctl query '.ltm.pool | keys' bigip.conf
f5ctl irule lint example.irule
f5ctl stats bigip://reader@192.0.2.1
f5ctl cleanup estate:shops.estate
```

Each command that reads a configuration takes a file, an archive, a live device
or an estate of them. See [Inputs](docs/manual.md#inputs-inputs) in the manual
and the [example](examples/read-an-estate.sh). No command changes the
configuration of a device.

## Build from source

Use Git with SHA-256 repository support and the Rust toolchain selected by
`rust-toolchain.toml`. The sync script puts the tcl-lsp revision in
`tcl-lsp.rev` in `.deps/`, with the BIG-IP repositories that tcl-lsp pins.
A `NAME.rev` file here replaces the pin of tcl-lsp for the repository `NAME`.
Every crate comes from that one set, so an update changes only the `.rev` files
and `Cargo.lock`. Delete a `NAME.rev` when tcl-lsp pins the same or a newer
commit.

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
