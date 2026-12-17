// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
// A GUI program in every build, debug included: Windows never opens a black console window for it. The CLI writes
// to the pipe it was given, or to the terminal it was started from (console.rs).
#![windows_subsystem = "windows"]

mod cli;
mod console;
mod ocr;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--cli") => {
            console::attach();
            let code = match cli::run(&args[1..]) {
                Ok(()) => 0,
                Err(error) => {
                    let usage = error.is::<cli::Usage>();
                    cli::print_error(&error);
                    if usage { 2 } else { 1 }
                }
            };
            std::process::exit(code);
        }
        Some("--version") => {
            console::attach();
            println!("INGODOCR {}", env!("CARGO_PKG_VERSION"));
        }
        Some("--help" | "-h") => {
            console::attach();
            println!("{}", cli::HELP);
        }
        Some(other) => {
            console::attach();
            eprintln!("Unknown argument {other}. Run ingodocr.exe --help.");
            std::process::exit(2);
        }
        None => console::notice(
            "INGODOCR",
            "INGODOCR's window arrives in the next build (P1).\n\nToday INGODOCR works from the command line:\n  ingodocr.exe --cli ocr page.png --to pdf,docx\n\nSee docs\\CLI.md.",
        ),
    }
}
