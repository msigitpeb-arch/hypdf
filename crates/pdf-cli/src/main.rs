mod args;
mod commands;

use std::process::ExitCode;

/// The Windows allocator makes parallel image encoding slower than a single thread.
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    let result = args::parse(std::env::args().skip(1)).and_then(commands::run);
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}
