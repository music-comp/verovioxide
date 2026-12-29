use std::process::ExitCode;

fn main() -> ExitCode {
    verovioxide_cli::entry(std::env::args_os())
}
