// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! INGODOCR, one app for Windows and Android. Windows starts in `desktop_main` (main.rs): the window, or the CLI
//! with `--cli`. Android starts in `mobile_main`: the same window and commands, with the Thai model inside the app
//! (mobile.rs). The CLI, hot folders, the phone page and the local brain are for the computer only.

mod app;
#[cfg(desktop)]
mod cli;
mod console;
mod core;
mod folders;
mod godo;
#[cfg(mobile)]
mod mobile;
mod ocr;
mod packs;
mod phone;
mod settings;
mod skills;
mod store;

/// Windows: the window, or the CLI (`--cli`, `--watch`, `--version`, `--help`).
#[cfg(desktop)]
pub fn desktop_main() {
    packs::init();
    skills::first_start();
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

/// Android: the app's window.
#[cfg(mobile)]
#[tauri::mobile_entry_point]
pub fn mobile_main() {
    app::run(Vec::new());
}
