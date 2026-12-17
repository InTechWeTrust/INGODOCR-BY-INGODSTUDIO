// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Language packs: PaddlePaddle's own ONNX recognizers on Hugging Face, each pinned to a commit and checked by
//! SHA-256, downloaded into the app's packs folder on request. A pack is rec.onnx, rec_dict.txt (taken from the
//! model's inference.yml), config.json (how the engine reads with it), LICENSE and NOTICE. Detection comes from the
//! OpenThai pack every install has (its det.onnx is PP-OCRv6_tiny_det), so a pack is only its recognizer.

mod yml;

use anyhow::{Context, Result, bail};
pub use ingod_engine::Lang;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
pub use yml::character_dict;

/// One downloadable file of a pack.
pub struct Remote {
    pub url: &'static str,
    pub sha256: &'static str,
    pub size: u64,
}

/// A language pack in the catalogue.
pub struct Pack {
    pub lang: Lang,
    pub title_th: &'static str,
    pub title_en: &'static str,
    pub model: Remote,
    pub yml: Remote,
    /// Shown with every reading, and in the pack's NOTICE.
    pub credit: &'static str,
    pub source: &'static str,
    /// The pack's settings on top of the OpenThai pack's (see `ingod_engine::openthai::Config::apply`).
    pub config: &'static str,
}

// space_hint: measured on tests/fixtures/cjk_*.png; 0.02 restores every space of the Chinese and Japanese pages and
// adds none inside words; the Korean model writes most spaces itself and 0.2 adds only true ones.
const CJK_CONFIG: &str = r#"{"thai_text": false, "vertical_text": true, "marks": {"enabled": false}, "join": {"decimal_comma": false},
 "rec": {"plain": true, "space_hint": 0.02, "drop_below": 0.5, "min_chars": 1, "junk_below": 0.0, "min_chars_digits": null, "min_chars_latin": false}}"#;
const KO_CONFIG: &str = r#"{"thai_text": false, "vertical_text": false, "marks": {"enabled": false}, "join": {"decimal_comma": false},
 "rec": {"plain": true, "space_hint": 0.2, "drop_below": 0.5, "min_chars": 1, "junk_below": 0.0, "min_chars_digits": null, "min_chars_latin": false}}"#;

pub const PACKS: [Pack; 2] = [
    Pack {
        lang: Lang::ZhJa,
        title_th: "จีน (ตัวย่อ ตัวเต็ม) · ญี่ปุ่น · อังกฤษ",
        title_en: "Chinese (simplified, traditional) · Japanese · English",
        model: Remote {
            url: "https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx/resolve/b8f84f0b80c529de40b4fbb3544b84fa7233a513/inference.onnx",
            sha256: "5435fd747c9e0efe15a96d0b378d5bd157e9492ed8fd80edf08f30d02fa24634",
            size: 21_159_378,
        },
        yml: Remote {
            url: "https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx/resolve/b8f84f0b80c529de40b4fbb3544b84fa7233a513/inference.yml",
            sha256: "ab078671bb49f06228eadccd34f1bb501e157f7a047095ffb943ba81512c77d1",
            size: 150_579,
        },
        credit: "PP-OCRv6_small_rec by PaddlePaddle (Apache-2.0)",
        source: "https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx (commit b8f84f0b80c529de40b4fbb3544b84fa7233a513)",
        config: CJK_CONFIG,
    },
    Pack {
        lang: Lang::Ko,
        title_th: "เกาหลี · อังกฤษ",
        title_en: "Korean · English",
        model: Remote {
            url: "https://huggingface.co/PaddlePaddle/korean_PP-OCRv5_mobile_rec_onnx/resolve/5c6f574b8e2230adf4287b33e736d71b9fabd28e/inference.onnx",
            sha256: "92f0b7785e64fc9090106a241cf4c1eb97472824558272751b88a2a4476d3a08",
            size: 13_418_787,
        },
        yml: Remote {
            url: "https://huggingface.co/PaddlePaddle/korean_PP-OCRv5_mobile_rec_onnx/resolve/5c6f574b8e2230adf4287b33e736d71b9fabd28e/inference.yml",
            sha256: "f757fa1c40e99edcf27e9cce879b93eb2a51fa46f5ef39095689b8c37dd75998",
            size: 96_039,
        },
        credit: "korean_PP-OCRv5_mobile_rec by PaddlePaddle (Apache-2.0)",
        source: "https://huggingface.co/PaddlePaddle/korean_PP-OCRv5_mobile_rec_onnx (commit 5c6f574b8e2230adf4287b33e736d71b9fabd28e)",
        config: KO_CONFIG,
    },
];

const APACHE: &str = include_str!("../../../third-party/LICENSE-Apache-2.0.txt");

/// The catalogue entry of a language (None for Thai, which comes with the app).
pub fn pack(lang: Lang) -> Option<&'static Pack> {
    PACKS.iter().find(|p| p.lang == lang)
}

/// Download size of a pack in bytes.
pub fn size(p: &Pack) -> u64 {
    p.model.size + p.yml.size
}

/// Downloads and checks a pack into `root\<folder>`, reporting (bytes so far, bytes in all). The pack appears only
/// when every file is in and checked; `stop` returning true abandons it.
pub fn install(p: &Pack, root: &Path, progress: &mut dyn FnMut(u64, u64), stop: &dyn Fn() -> bool) -> Result<PathBuf> {
    let dest = root.join(p.lang.folder());
    let part = root.join(format!("{}.part", p.lang.folder()));
    if part.exists() {
        std::fs::remove_dir_all(&part).with_context(|| format!("remove {}", part.display()))?;
    }
    std::fs::create_dir_all(&part).with_context(|| format!("create {}", part.display()))?;
    let total = size(p);
    let client = ingod_net::client().timeout(None).connect_timeout(std::time::Duration::from_secs(20)).build()?;
    let result = (|| -> Result<()> {
        let mut done = 0u64;
        let yml = fetch(&client, &p.yml, &mut done, total, progress, stop)?;
        let dict = character_dict(std::str::from_utf8(&yml).context("inference.yml is not UTF-8")?)?;
        if dict.is_empty() {
            bail!("inference.yml has no character_dict");
        }
        let onnx = fetch(&client, &p.model, &mut done, total, progress, stop)?;
        std::fs::write(part.join("rec.onnx"), onnx)?;
        std::fs::write(part.join("rec_dict.txt"), dict.join("\n") + "\n")?;
        let mut cfg: serde_json::Value = serde_json::from_str(p.config)?;
        cfg["credit"] = p.credit.into();
        cfg["source"] = p.source.into();
        cfg["base"] = ingod_engine::OPENTHAI_PACK.into();
        std::fs::write(part.join("config.json"), serde_json::to_string_pretty(&cfg)?)?;
        std::fs::write(part.join("LICENSE"), APACHE)?;
        std::fs::write(
            part.join("NOTICE"),
            format!(
                "{}\nSource: {}\nrec.onnx is the model file as published; rec_dict.txt is the character_dict of its inference.yml.\nLicensed under the Apache License 2.0 (LICENSE).\n",
                p.credit, p.source
            ),
        )?;
        Ok(())
    })();
    if let Err(e) = result {
        let _ = std::fs::remove_dir_all(&part);
        return Err(e);
    }
    if dest.exists() {
        std::fs::remove_dir_all(&dest).with_context(|| format!("remove old {}", dest.display()))?;
    }
    std::fs::rename(&part, &dest).with_context(|| format!("move {} into place", dest.display()))?;
    Ok(dest)
}

/// Removes an installed pack from `root`.
pub fn remove(lang: Lang, root: &Path) -> Result<()> {
    let dir = root.join(lang.folder());
    if lang == Lang::Th || !dir.exists() {
        return Ok(());
    }
    std::fs::remove_dir_all(&dir).with_context(|| format!("remove {}", dir.display()))
}

fn fetch(
    client: &reqwest::blocking::Client,
    r: &Remote,
    done: &mut u64,
    total: u64,
    progress: &mut dyn FnMut(u64, u64),
    stop: &dyn Fn() -> bool,
) -> Result<Vec<u8>> {
    let mut resp = client.get(r.url).send().with_context(|| format!("download {}", r.url))?;
    if !resp.status().is_success() {
        bail!("download {}: HTTP {}", r.url, resp.status());
    }
    let mut body = Vec::with_capacity(r.size as usize);
    let mut buf = vec![0u8; 256 * 1024];
    let mut hash = Sha256::new();
    loop {
        if stop() {
            bail!("cancelled");
        }
        let n = resp.read(&mut buf).with_context(|| format!("download {}", r.url))?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
        body.write_all(&buf[..n])?;
        *done += n as u64;
        progress((*done).min(total), total);
        if body.len() as u64 > r.size + 1024 {
            bail!("{} is larger than expected", r.url);
        }
    }
    let got: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if got != r.sha256 {
        bail!("{}: SHA-256 {got} does not match the catalogue", r.url);
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_is_whole() {
        for p in &PACKS {
            assert_eq!(p.model.sha256.len(), 64);
            assert_eq!(p.yml.sha256.len(), 64);
            assert!(p.model.url.contains("/resolve/") && !p.model.url.contains("/main/"), "pinned to a commit");
            let v: serde_json::Value = serde_json::from_str(p.config).expect("config json");
            assert_eq!(v["rec"]["plain"], true);
        }
        assert!(pack(Lang::Th).is_none());
    }
}
