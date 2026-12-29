# SPDX-License-Identifier: MIT
# Source this file in Fish.

function _f5_cli_require
    if command -q $argv[1]
        return 0
    end
    printf '%s is required. Install f5-cli from %s.\n' $argv[1] 'https://github.com/bitwisecook/f5-cli/releases' >&2
    return 127
end

function f5ctl_require --description 'Check for an installed f5ctl'
    _f5_cli_require f5ctl
end

function f5ctl_run --description 'Run f5ctl and preserve its exit status'
    f5ctl_require; or return $status
    command f5ctl $argv
end

function f5ctl_endpoint --description 'Parse a BIG-IP destination'
    f5ctl_run endpoint $argv
end

function f5ctl_monitor_policy --description 'Parse a pool monitor policy'
    f5ctl_run monitor-policy $argv
end

function f5ctl_archive_read --description 'Read an object from a saved configuration'
    f5ctl_run archive-read $argv
end

function f5ctl_rehearse --description 'Rehearse a deployment on fixtures'
    f5ctl_run rehearse $argv
end

function f5ctl_read --description 'Read a named BIG-IP object'
    f5ctl_run read $argv
end

function f5ctl_plan_pool_description --description 'Store a pool description change preview'
    f5ctl_run plan-pool-description $argv
end

function f5ctl_apply --description 'Submit a stored change preview'
    f5ctl_run apply $argv
end

function f5ctl_run_status --description 'Read the status of an admitted run'
    f5ctl_run run-status $argv
end

function f5ctl_resume --description 'Resolve an admitted run'
    f5ctl_run resume $argv
end

function f5q_json --description 'Run a query without credential prompts and return JSON'
    _f5_cli_require f5q; or return $status
    command f5q --no-prompt --json $argv
end

function f5_irule --description 'Use the iRule commands in f5'
    _f5_cli_require f5; or return $status
    command f5 irule $argv
end
