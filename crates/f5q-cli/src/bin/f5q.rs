// SPDX-License-Identifier: MIT

//! The F5Q query command.

fn main() -> std::process::ExitCode {
    f5q_cli::run_f5q(std::env::args_os())
}
