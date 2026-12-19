// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Android start-up: the data folder is the one Android gives the app. INGODOCR carries no model: the person
//! downloads the files from each owner's page and picks them in Settings → Models, which copies them into
//! `<data>/models` (as on Windows).

use anyhow::Result;
use std::path::Path;

/// Points the app at its Android data folder and its Models folder.
pub fn prepare(data: &Path) -> Result<()> {
    crate::store::set_data_dir(data.to_path_buf());
    crate::packs::init();
    ingod_engine::set_pack_dir(crate::packs::root());
    crate::skills::first_start();
    Ok(())
}
