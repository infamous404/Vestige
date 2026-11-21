//! The `vestige` command. See `docs/cli.md` or `vestige help`.

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let stdin = std::io::stdin();
    let mut stdin = stdin.lock();
    let mut out = std::io::stdout().lock();
    let mut err = std::io::stderr().lock();
    let mut io = vestige_cli::Io {
        stdin: &mut stdin,
        out: &mut out,
        err: &mut err,
    };
    let exit = vestige_cli::run(&args, &mut io, &vestige_cli::Context::production());
    ExitCode::from(exit as u8)
}
