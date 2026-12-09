//! `devsweep` binary — thin entry point for the [`rdevsweep`] library crate.

use std::process::ExitCode;

fn main() -> ExitCode {
    rdevsweep::main_exit_code()
}
