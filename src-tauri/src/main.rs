// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
// A GUI program in every build, debug included: Windows never opens a black console window for it. The CLI writes
// to the pipe it was given, or to the terminal it was started from (console.rs).
#![windows_subsystem = "windows"]

mod app;
mod cli;
mod console;
mod core;
mod folders;
mod godo;
mod ocr;
mod phone;
mod settings;
mod store;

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
        Some("--watch") => {
            console::attach();
            if let Err(e) = cli::watch() {
                cli::print_error(&e);
                std::process::exit(1);
            }
        }
        Some("--version") => {
            console::attach();
            println!("INGODOCR {}", env!("CARGO_PKG_VERSION"));
        }
        Some("--help" | "-h") => {
            console::attach();
            println!("{}", cli::HELP);
        }
        _ => {
            // Files given to the program ("Open with", drag onto the icon) are read when the window opens.
            let files: Vec<_> = args.iter().map(std::path::PathBuf::from).filter(|p| p.exists()).collect();
            if files.len() < args.len() {
                console::attach();
                eprintln!("Unknown argument. Run ingodocr.exe --help.");
                std::process::exit(2);
            }
            app::run(files);
        }
    }
}
