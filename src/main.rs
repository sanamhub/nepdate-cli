//! The `nepdate` binary. Everything else is in the library half of the crate (`src/lib.rs`).

fn main() -> std::process::ExitCode {
    nepalidate_cli::main()
}
