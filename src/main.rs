#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    let value = std::env::args().nth(1);
    match value.as_deref() {
        Some("--version") => println!("akros-fixture {}", env!("CARGO_PKG_VERSION")),
        _ => match value.as_deref().unwrap_or("42").parse::<u64>() {
            Ok(number) => println!("{}", itoa::Buffer::new().format(number)),
            Err(_) => {
                eprintln!("expected a nonnegative integer");
                return ExitCode::from(64);
            }
        },
    }
    ExitCode::SUCCESS
}
