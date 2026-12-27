# Use the F5 commands in shell scripts

Install the tools you need from the
[f5-cli releases](https://github.com/bitwisecook/f5-cli/releases). Put the
commands on your `PATH`.

| Command | Use |
| --- | --- |
| [`f5ctl`](../docs/f5ctl.md) | Read and control BIG-IP through the SDK. |
| [`f5q`](../docs/manual.md) | Run an F5Q query. |
| `f5` | Run command groups such as `f5 irule` and `f5 query`. |

Load `f5ctl.sh` with `source` in Bash or Zsh. Load `f5ctl.fish` with
`source` in Fish. Use the files from the release's shell archive or from
this directory.

Each helper forwards the arguments you supply and preserves standard
output, standard error and the exit status. If the required command is
missing, the helper reports the release location and returns 127.

## Handle a read in Bash or Zsh

```sh
if view=$(f5ctl_read ltm/pool /Common/checkout); then
    printf '%s\n' "$view"
else
    result=$?
    printf 'Could not read the pool (status %s)\n' "$result" >&2
    exit "$result"
fi
```

## Handle a read in Fish

```fish
if f5ctl_read ltm/pool /Common/checkout
    echo 'Read complete' >&2
else
    set -l result $status
    printf 'Could not read the pool (status %s)\n' $result >&2
    exit $result
end
```

In each shell, quote a path or expression that contains spaces. The
read uses the connection settings in the [f5ctl guide](../docs/f5ctl.md).

## Select a helper

| Helper | Use |
| --- | --- |
| `f5ctl_require`, `f5ctl_run` | Check the dependency or run any `f5ctl` subcommand. |
| `f5ctl_read`, `f5ctl_archive_read` | Read live or saved observations. |
| `f5ctl_plan_pool_description`, `f5ctl_apply` | Review a stored preview and apply it in a separate call. |
| `f5ctl_run_status`, `f5ctl_resume` | Inspect or continue an existing run. |
| `f5ctl_endpoint`, `f5ctl_monitor_policy`, `f5ctl_rehearse` | Parse values or exercise a deployment fixture. |
| `f5q_json` | Run an F5Q query as JSON. It disables credential prompts. |
| `f5_irule` | Run the selected `f5 irule` subcommand. |

A non-zero status from `f5ctl_apply` can occur after the SDK admits a run.
Use the original request ID with `f5ctl_run_status` before deciding how
to continue. Do not start a new request to resolve the original one.
