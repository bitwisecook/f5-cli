# F5 CLI

| Command | Use |
| --- | --- |
| [`f5ctl`](docs/f5ctl.md) | Read and control BIG-IP through the SDK. |
| [`f5q`](docs/manual.md) | Run a standalone F5Q query. |
| `f5` | Run command groups such as `irule` and `query`. The query group uses the same implementation as `f5q`. |

Use the [shell libraries](shell/README.md) in Bash, Fish and Zsh. Use
[the BIG-IP MCP server](crates/f5-mcp/README.md) and the agent skills for
[traffic-map evidence](skills/bigip-traffic-map/SKILL.md) and
[SDK layer selection](skills/bigip-sdk-layers/SKILL.md).

- [Manual](docs/manual.md)
- [Language grammar](https://github.com/bitwisecook/f5q-rs/blob/main/docs/references/f5_query/dsl.md)
- [Builtins](https://github.com/bitwisecook/f5q-rs/blob/main/docs/references/f5_query/builtins.md)

## Install

Choose the tool and platform from the [f5-cli releases](https://github.com/bitwisecook/f5-cli/releases).
Use the release asset for the command you need. The existing installer continues
to install the umbrella command as `f5`.

```sh
f5 query '.ltm.pool[].name' bigip.conf
f5 irule lint example.irule
f5 stats bigip://reader@192.0.2.1
f5 cleanup estate:shops.estate
```

Each command that reads a configuration takes a file, an archive, a live device
or an estate of them. See [Inputs](docs/manual.md#inputs-inputs) in the manual
and the [example](examples/read-an-estate.sh). See the [checked control workflow](docs/f5ctl.md#read-and-control-a-device)
to apply a configuration change.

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
