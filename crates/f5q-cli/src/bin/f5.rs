// SPDX-License-Identifier: MIT

//! The F5 umbrella command.

fn main() -> std::process::ExitCode {
    f5q_cli::run_f5(std::env::args_os())
}
