# Use f5ctl in shell scripts

Install the `f5ctl` asset for your platform from the
[f5-cli releases](https://github.com/bitwisecook/f5-cli/releases). Verify
its entry in the release's `SHA256SUMS`. Put the executable on your
`PATH` as `f5ctl` or `f5ctl.exe` on Windows.

`f5ctl` calls the BIG-IP Control SDK in its own process. F5Q queries use
[`f5q`](manual.md) or `f5 query`. Use the
[Bash, Fish and Zsh helpers](../shell/README.md) to call them as shell functions.

## Read and control a device

Set `BIGIP_HOST` to the management host and optional port, and set
`BIGIP_USERNAME` to an authorised account. The SDK reads `BIGIP_PASSWORD`
from the environment when it logs in. If the device uses a private
certificate authority, set `BIGIP_CA_FILE` to its PEM certificate file.
The command verifies the server certificate.

```sh
f5ctl read ltm/pool /Common/checkout
```

To plan a change, choose a request ID and keep it with the preview. The
plan command reads the baseline and writes a document that you can review.
It does not submit a change.

```sh
f5ctl plan-pool-description checkout-42 /Common/checkout 'checkout demo' > preview.json
```

Review the preview for blockers, the target and the expected change. Set
`BIGIP_JOURNAL` to the durable journal directory for this authority. Run
`apply` when you approve the stored preview. The SDK qualifies it against
fresh evidence before admission. A change to the baseline can stop it.

```sh
f5ctl apply preview.json
f5ctl run-status checkout-42
```

Keep the same journal, authority and request ID if a wait ends before you
get an outcome. Use `run-status` to inspect the journal. If you want to
continue an admitted run, use `f5ctl resume checkout-42`. It resumes that
run and can advance an admitted operation. A result of `satisfied` says
the requested state is present and the run has no winning attempt.

## Read a saved configuration

Choose the format of the archive and give a full object name. The optional
link paths select the related objects to include in the view.

```sh
f5ctl archive-read scf 'saved configuration.scf' ltm/virtual \
  /Tenant/App/checkout default-pool.monitor
```

The `requested` record gives the name, kind and presence. Read `view`
for the saved observations and their coverage. A presence of `unknown`
means that the archive did not establish the presence or absence of that
object. A successful read of an archive describes the saved evidence.

## Validate values and rehearse a deployment

```sh
f5ctl endpoint '/Common/App/[2001:db8::1%0]:any'
f5ctl monitor-policy 'min 1 of { /Common/Checkout/tcp /Common/https }'
f5ctl rehearse path/to/checkout-rehearsal.json
```

Use the [checkout fixture](https://github.com/bitwisecook/bigip-control-rs/blob/main/fixtures/estate/checkout-rehearsal.json)
with the rehearsal command. Inspect the returned stages and participants.
A rehearsal exercises fixture devices. No live device connection is needed.

## Handle the result

An operation emits one JSON value on standard output and returns 0 when
it can report a result. Read the result to determine the observed state
or rehearsal outcome. A failed operation returns 1. Incorrect command
syntax returns 2. Diagnostics go to standard error. Use `f5ctl --help`
for the available arguments.

## Build from source

Use the repository's [pinned dependencies](../README.md#build-from-source).
Build and test the command with:

```sh
bash scripts/dev/sync-dependencies.sh
cargo build --locked --release -p f5ctl
cargo test --locked -p f5ctl
```
