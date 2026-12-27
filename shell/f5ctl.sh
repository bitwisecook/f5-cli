# SPDX-License-Identifier: MIT
# Source this file in Bash or Zsh.

_f5_cli_require() {
    if [ -n "${ZSH_VERSION:-}" ]; then
        whence -p "$1" >/dev/null 2>&1 && return 0
    else
        hash -d "$1" 2>/dev/null || :
        type -P "$1" >/dev/null 2>&1 && return 0
    fi
    printf '%s is required. Install f5-cli from %s.\n' "$1" 'https://github.com/bitwisecook/f5-cli/releases' >&2
    return 127
}

f5ctl_require() { _f5_cli_require f5ctl; }

f5ctl_run() {
    f5ctl_require || return $?
    command f5ctl "$@"
}

f5ctl_endpoint() { f5ctl_run endpoint "$@"; }
f5ctl_monitor_policy() { f5ctl_run monitor-policy "$@"; }
f5ctl_archive_read() { f5ctl_run archive-read "$@"; }
f5ctl_rehearse() { f5ctl_run rehearse "$@"; }
f5ctl_read() { f5ctl_run read "$@"; }
f5ctl_plan_pool_description() { f5ctl_run plan-pool-description "$@"; }
f5ctl_apply() { f5ctl_run apply "$@"; }
f5ctl_run_status() { f5ctl_run run-status "$@"; }
f5ctl_resume() { f5ctl_run resume "$@"; }

f5q_json() {
    _f5_cli_require f5q || return $?
    command f5q --no-prompt --json "$@"
}

f5_irule() {
    _f5_cli_require f5 || return $?
    command f5 irule "$@"
}
