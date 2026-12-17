// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Android start-up: the data folder is the one Android gives the app, and the OpenThai model (about 8 MB) is
//! inside the app itself, written out to `<data>/packs` the first time (and again after an update that changes it).
//! Other language packs download into the same folder, as on Windows.

use anyhow::{Context, Result};
use std::path::Path;

macro_rules! pack_file {
    ($name:literal) => {
        ($name, include_bytes!(concat!("../../resources/packs/OpenThai2.2-OCR-Text-20261127/", $name)).as_slice())
    };
}

const OPENTHAI: [(&str, &[u8]); 8] = [
    pack_file!("NOTICE"),
    pack_file!("config.json"),
    pack_file!("det.onnx"),
    pack_file!("det.yml"),
    pack_file!("judge9.onnx"),
    pack_file!("rec.onnx"),
    pack_file!("rec2.onnx"),
    pack_file!("rec_dict.txt"),
];

/// Points the app at its Android data folder and puts the OpenThai model there.
pub fn prepare(data: &Path) -> Result<()> {
    crate::store::set_data_dir(data.to_path_buf());
    let packs = crate::packs::root();
    ingod_engine::set_pack_dir(packs.clone());
    let dir = packs.join(ingod_engine::OPENTHAI_PACK);
    std::fs::create_dir_all(&dir).with_context(|| dir.display().to_string())?;
    for (name, bytes) in OPENTHAI {
        let path = dir.join(name);
        let same = std::fs::metadata(&path).is_ok_and(|m| m.len() == bytes.len() as u64);
        if !same {
            let part = dir.join(format!("{name}.part"));
            std::fs::write(&part, bytes).with_context(|| part.display().to_string())?;
            std::fs::rename(&part, &path).with_context(|| path.display().to_string())?;
        }
    }
    Ok(())
}
