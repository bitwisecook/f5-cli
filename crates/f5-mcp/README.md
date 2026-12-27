# BIG-IP MCP server

`f5-mcp` is a native read-only server for local MCP clients. It uses standard
input and output, so the client can start it directly.

Install the `f5-mcp` asset from the
[f5-cli releases](https://github.com/bitwisecook/f5-cli/releases), or build
from the workspace after staging its pinned dependencies.

```sh
cargo build --locked -p f5-mcp
cargo test --locked -p f5-mcp
```

Set the server command to the absolute path of `target/debug/f5-mcp`.
The server uses the official [Rust MCP SDK][rust-sdk]. It supports the
[current stateless protocol][current-mcp] and the [2025-11-25 handshake][legacy-mcp].

| Operation | Inputs and result |
| --- | --- |
| `traffic_map` | `kind: profile\|event\|flow` and an identifier. Returns typed traffic facts, immutable registry citations and an explicit unknown result for missing names. |
| `sdk_guide` | A task such as `read_archive`, `read_native_route`, `check_change` or `recover_run`. Returns a responsible layer, relevant calls, evidence to keep and SDK manual links. |
| `bigip://catalogue/mcp` | A fixed resource that explains evidence boundaries. |

Call `traffic_map` with `{"kind":"event","name":"HTTP_REQUEST_DATA"}` to see
its setup event, collection protocols, and the side for an explicit collect.
Use `{"kind":"flow","name":"tcp_clientssl_http"}` for one representative
flow and its conditional steps. These results come from the typed
`tcl-registry` dependency at the revision in the workspace's `tcl-lsp.rev`.
They describe type-level relationships. To verify actual attachments or
firing, obtain source-specific evidence separately.

Call `sdk_guide` with `{"task":"recover_run"}` to find the journal owner,
same-run calls and the wait and recovery contract in the SDK design.

[rust-sdk]: https://github.com/modelcontextprotocol/rust-sdk
[current-mcp]: https://modelcontextprotocol.io/specification/2026-07-28/basic
[legacy-mcp]: https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle
