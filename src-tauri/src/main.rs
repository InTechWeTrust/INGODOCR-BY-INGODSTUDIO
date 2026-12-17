// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
// A GUI program in every build, debug included: Windows never opens a black console window for it. The CLI writes
// to the pipe it was given, or to the terminal it was started from (console.rs).
#![windows_subsystem = "windows"]

fn main() {
    ingodocr_app::desktop_main();
}
