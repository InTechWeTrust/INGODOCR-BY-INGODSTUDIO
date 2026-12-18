// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! The models INGODOCR reads with, and putting them in place. INGODOCR ships no model and downloads none: the person
//! downloads each file from its owner's Hugging Face page (pinned here by commit, size and SHA-256) and drops it
//! into the Models folder as it is. `scan` recognises the files by size and SHA-256 (whatever the browser named
//! them: two packs both publish `inference.onnx`) and, once a model's files are all there, moves them into the
//! model's own folder. The OpenThai files are kept as published; a PaddlePaddle recognizer becomes rec.onnx,
//! rec_dict.txt (the character_dict of its inference.yml), config.json (how the engine reads with it), LICENSE and
//! NOTICE. Detection comes from the OpenThai model (its det.onnx is PP-OCRv6_tiny_det), so a pack is only its
//! recognizer.

mod yml;

use anyhow::{Context, Result, bail};
pub use ingod_engine::Lang;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
pub use yml::character_dict;

/// One file as its owner publishes it.
pub struct File {
    pub name: &'static str,
    pub sha256: &'static str,
    pub size: u64,
}

/// What becomes of a model's files in its folder.
pub enum Kind {
    /// Kept as published (OpenThai2.2-OCR-Text), plus the Apache-2.0 text the upstream repository leaves out.
    AsPublished,
    /// A PaddlePaddle recognizer (`inference.onnx` + `inference.yml`) with INGODOCR's reading settings for it, on top
    /// of the OpenThai model's (see `ingod_engine::openthai::Config::apply`).
    Paddle { config: &'static str },
}

/// A model in the catalogue.
pub struct Model {
    pub lang: Lang,
    pub title_th: &'static str,
    pub title_en: &'static str,
    /// Hugging Face repository and the commit the files are pinned to.
    pub repo: &'static str,
    pub commit: &'static str,
    pub files: &'static [File],
    /// Shown with every reading, and in the model's NOTICE.
    pub credit: &'static str,
    pub kind: Kind,
}

impl Model {
    /// The owner's page, at the pinned commit: where the person reads the license and downloads.
    pub fn page(&self) -> String {
        format!("https://huggingface.co/{}/tree/{}", self.repo, self.commit)
    }

    /// The direct download link of one file, at the pinned commit (opened in the person's browser).
    pub fn url(&self, f: &File) -> String {
        format!("https://huggingface.co/{}/resolve/{}/{}", self.repo, self.commit, f.name)
    }

    /// Bytes to download in all.
    pub fn size(&self) -> u64 {
        self.files.iter().map(|f| f.size).sum()
    }

    pub fn folder(&self) -> &'static str {
        self.lang.folder()
    }
}

// space_hint: measured on tests/fixtures/cjk_*.png; 0.02 restores every space of the Chinese and Japanese pages and
// adds none inside words; the Korean model writes most spaces itself and 0.2 adds only true ones.
const CJK_CONFIG: &str = r#"{"thai_text": false, "vertical_text": true, "marks": {"enabled": false}, "join": {"decimal_comma": false},
 "rec": {"plain": true, "space_hint": 0.02, "drop_below": 0.5, "min_chars": 1, "junk_below": 0.0, "min_chars_digits": null, "min_chars_latin": false}}"#;
const KO_CONFIG: &str = r#"{"thai_text": false, "vertical_text": false, "marks": {"enabled": false}, "join": {"decimal_comma": false},
 "rec": {"plain": true, "space_hint": 0.2, "drop_below": 0.5, "min_chars": 1, "junk_below": 0.0, "min_chars_digits": null, "min_chars_latin": false}}"#;

pub const MODELS: [Model; 3] = [
    Model {
        lang: Lang::Th,
        title_th: "ไทย · อังกฤษ",
        title_en: "Thai · English",
        repo: "iapp/OpenThai2.2-OCR-Text-20261127",
        commit: "81237a7e44cee9588ca31bea0f0abdf0653adcb1",
        // as in the repository's own SHA256SUMS at that commit
        files: &[
            File {
                name: "det.onnx",
                sha256: "193bab7a04fca699a6c82e6abb5b81bdb28177f0abd4062552b04908dafb19f8",
                size: 1_780_590,
            },
            File {
                name: "rec.onnx",
                sha256: "82ec89533346faadcb30df96703dad2dd7521de65709e60d83fd9745b8968124",
                size: 2_392_837,
            },
            File {
                name: "rec2.onnx",
                sha256: "6ec0f96f5ade665fc7eb33a9800ed055bc220870cbf963cf97c4750e64cd27ce",
                size: 2_392_837,
            },
            File {
                name: "judge9.onnx",
                sha256: "8e421711f75ecdfa974677f0b76e0771af6cd64170bde0b299c7fe02343e242a",
                size: 1_689_357,
            },
            File {
                name: "rec_dict.txt",
                sha256: "259ef2636cec0eeae225ae9fd9a63fa9305285650c22d7ec34fe8a82b24c2f1a",
                size: 1_783,
            },
            File {
                name: "det.yml",
                sha256: "3ac018be6f97499a08faa3bbdeb33640968d9307f6736d152902747a9f259593",
                size: 883,
            },
            File {
                name: "config.json",
                sha256: "1964a8bcbbb62fd471a8e5d518d460381e066374f33418731000439258d3ac8d",
                size: 520,
            },
            File {
                name: "NOTICE",
                sha256: "bf146b77496b7893d28a5900dc7286631c767429240b61ba04aa1d495a86168d",
                size: 1_117,
            },
        ],
        credit: ingod_engine::openthai::CREDIT,
        kind: Kind::AsPublished,
    },
    Model {
        lang: Lang::ZhJa,
        title_th: "จีน (ตัวย่อ ตัวเต็ม) · ญี่ปุ่น · อังกฤษ",
        title_en: "Chinese (simplified, traditional) · Japanese · English",
        repo: "PaddlePaddle/PP-OCRv6_small_rec_onnx",
        commit: "b8f84f0b80c529de40b4fbb3544b84fa7233a513",
        files: &[
            File {
                name: "inference.onnx",
                sha256: "5435fd747c9e0efe15a96d0b378d5bd157e9492ed8fd80edf08f30d02fa24634",
                size: 21_159_378,
            },
            File {
                name: "inference.yml",
                sha256: "ab078671bb49f06228eadccd34f1bb501e157f7a047095ffb943ba81512c77d1",
                size: 150_579,
            },
        ],
        credit: "PP-OCRv6_small_rec by PaddlePaddle (Apache-2.0)",
        kind: Kind::Paddle { config: CJK_CONFIG },
    },
    Model {
        lang: Lang::Ko,
        title_th: "เกาหลี · อังกฤษ",
        title_en: "Korean · English",
        repo: "PaddlePaddle/korean_PP-OCRv5_mobile_rec_onnx",
        commit: "5c6f574b8e2230adf4287b33e736d71b9fabd28e",
        files: &[
            File {
                name: "inference.onnx",
                sha256: "92f0b7785e64fc9090106a241cf4c1eb97472824558272751b88a2a4476d3a08",
                size: 13_418_787,
            },
            File {
                name: "inference.yml",
                sha256: "f757fa1c40e99edcf27e9cce879b93eb2a51fa46f5ef39095689b8c37dd75998",
                size: 96_039,
            },
        ],
        credit: "korean_PP-OCRv5_mobile_rec by PaddlePaddle (Apache-2.0)",
        kind: Kind::Paddle { config: KO_CONFIG },
    },
];

const APACHE: &str = include_str!("../../../third-party/LICENSE-Apache-2.0.txt");

/// The catalogue entry of a language.
pub fn model(lang: Lang) -> &'static Model {
    MODELS.iter().find(|m| m.lang == lang).expect("every language has a model")
}

/// What a scan of the Models folder found.
#[derive(Debug, Default)]
pub struct Scan {
    /// Models whose files were all there and are now in place.
    pub installed: Vec<Lang>,
    /// Models with some files there and others still to download: (model, names still missing).
    pub waiting: Vec<(Lang, Vec<&'static str>)>,
    /// Files in the folder that are none of the models' files (left alone).
    pub unknown: Vec<String>,
}

/// Looks at the files lying directly in `root`, recognises the models' files by size and SHA-256, and moves every
/// model whose files are all there into `root\<its folder>`. Other files are left where they are.
pub fn scan(root: &Path) -> Result<Scan> {
    std::fs::create_dir_all(root).with_context(|| format!("create {}", root.display()))?;
    let mut found: HashMap<(usize, usize), PathBuf> = HashMap::new();
    let mut out = Scan::default();
    let mut entries: Vec<PathBuf> =
        std::fs::read_dir(root)?.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
    entries.sort();
    for path in entries {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if name.ends_with(".part") || name.eq_ignore_ascii_case("desktop.ini") {
            continue;
        }
        let size = std::fs::metadata(&path)?.len();
        let fits: Vec<(usize, usize)> = MODELS
            .iter()
            .enumerate()
            .flat_map(|(m, model)| model.files.iter().enumerate().map(move |(f, file)| (m, f, file)))
            .filter(|(_, _, file)| file.size == size)
            .map(|(m, f, _)| (m, f))
            .collect();
        let hit = if fits.is_empty() {
            None
        } else {
            let sum = sha256_file(&path)?;
            fits.into_iter().find(|&(m, f)| MODELS[m].files[f].sha256 == sum)
        };
        match hit {
            Some(key) => {
                found.entry(key).or_insert(path);
            }
            None => out.unknown.push(name),
        }
    }
    for (m, model) in MODELS.iter().enumerate() {
        let have: Vec<Option<&PathBuf>> = (0..model.files.len()).map(|f| found.get(&(m, f))).collect();
        if have.iter().all(Option::is_none) {
            continue;
        }
        if have.iter().any(Option::is_none) {
            let missing = model.files.iter().zip(&have).filter(|(_, h)| h.is_none()).map(|(f, _)| f.name).collect();
            out.waiting.push((model.lang, missing));
            continue;
        }
        let paths: Vec<&PathBuf> = have.into_iter().flatten().collect();
        assemble(model, &paths, root).with_context(|| format!("put the {} model in place", model.lang.id()))?;
        for p in paths {
            let _ = std::fs::remove_file(p);
        }
        out.installed.push(model.lang);
    }
    Ok(out)
}

/// Builds the model's folder from its files (in the catalogue's order) as `<folder>.part`, then swaps it in.
fn assemble(model: &Model, files: &[&PathBuf], root: &Path) -> Result<()> {
    let dest = root.join(model.folder());
    let part = root.join(format!("{}.part", model.folder()));
    if part.exists() {
        std::fs::remove_dir_all(&part).with_context(|| format!("remove {}", part.display()))?;
    }
    std::fs::create_dir_all(&part)?;
    let result = (|| -> Result<()> {
        match model.kind {
            Kind::AsPublished => {
                for (f, src) in model.files.iter().zip(files) {
                    std::fs::copy(src, part.join(f.name)).with_context(|| format!("copy {}", src.display()))?;
                }
            }
            Kind::Paddle { config } => {
                let (onnx, yml) = (files[0], files[1]);
                let text = std::fs::read_to_string(yml).context("inference.yml is not UTF-8")?;
                let dict = character_dict(&text)?;
                if dict.is_empty() {
                    bail!("inference.yml has no character_dict");
                }
                std::fs::copy(onnx, part.join("rec.onnx"))?;
                std::fs::write(part.join("inference.yml"), &text)?;
                std::fs::write(part.join("rec_dict.txt"), dict.join("\n") + "\n")?;
                let mut cfg: serde_json::Value = serde_json::from_str(config)?;
                cfg["credit"] = model.credit.into();
                cfg["source"] = format!("https://huggingface.co/{} (commit {})", model.repo, model.commit).into();
                cfg["base"] = ingod_engine::OPENTHAI_PACK.into();
                std::fs::write(part.join("config.json"), serde_json::to_string_pretty(&cfg)?)?;
                std::fs::write(
                    part.join("NOTICE"),
                    format!(
                        "{}\nSource: https://huggingface.co/{} (commit {})\nrec.onnx is the model file as published; rec_dict.txt is the character_dict of its inference.yml.\nLicensed under the Apache License 2.0 (LICENSE).\n",
                        model.credit, model.repo, model.commit
                    ),
                )?;
            }
        }
        std::fs::write(part.join("LICENSE"), APACHE)?;
        Ok(())
    })();
    if let Err(e) = result {
        let _ = std::fs::remove_dir_all(&part);
        return Err(e);
    }
    if dest.exists() {
        std::fs::remove_dir_all(&dest).with_context(|| format!("remove old {}", dest.display()))?;
    }
    std::fs::rename(&part, &dest).with_context(|| format!("move {} into place", dest.display()))
}

/// Copies a file the person picked (Android's picker gives bytes, not paths) into `root`, under a name not taken yet.
pub fn import(root: &Path, name: &str, bytes: &[u8]) -> Result<PathBuf> {
    std::fs::create_dir_all(root)?;
    let base = Path::new(name).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let base = if base.is_empty() || base.ends_with(".part") { "model-file".to_string() } else { base };
    let mut path = root.join(&base);
    let mut n = 1;
    while path.exists() {
        path = root.join(format!("{n}-{base}"));
        n += 1;
    }
    std::fs::write(&path, bytes).with_context(|| format!("write {}", path.display()))?;
    Ok(path)
}

/// Removes an installed model from `root`.
pub fn remove(lang: Lang, root: &Path) -> Result<()> {
    let dir = root.join(lang.folder());
    if !dir.exists() {
        return Ok(());
    }
    std::fs::remove_dir_all(&dir).with_context(|| format!("remove {}", dir.display()))
}

fn sha256_file(path: &Path) -> Result<String> {
    let mut f = std::fs::File::open(path).with_context(|| format!("open {}", path.display()))?;
    let mut hash = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
    }
    Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_is_whole() {
        for m in &MODELS {
            assert_eq!(m.commit.len(), 40, "pinned to a commit");
            for f in m.files {
                assert_eq!(f.sha256.len(), 64);
                assert!(m.url(f).contains("/resolve/") && !m.url(f).contains("/main/"));
            }
            if let Kind::Paddle { config } = m.kind {
                let v: serde_json::Value = serde_json::from_str(config).expect("config json");
                assert_eq!(v["rec"]["plain"], true);
                assert_eq!(m.files.len(), 2);
            }
        }
        for lang in Lang::ALL {
            assert_eq!(model(lang).lang, lang);
        }
    }

    #[test]
    fn scan_leaves_strangers_and_waits_for_the_rest() {
        let root = std::env::temp_dir().join(format!("ingodocr-scan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("notes.txt"), b"hello").unwrap();
        // same size as OpenThai's NOTICE but other bytes: not taken for it
        std::fs::write(root.join("NOTICE"), vec![b'x'; 1_117]).unwrap();
        let s = scan(&root).unwrap();
        assert!(s.installed.is_empty() && s.waiting.is_empty());
        assert_eq!(s.unknown.len(), 2);
        assert!(root.join("notes.txt").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn import_never_overwrites() {
        let root = std::env::temp_dir().join(format!("ingodocr-import-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let a = import(&root, "inference.onnx", b"a").unwrap();
        let b = import(&root, "../inference.onnx", b"b").unwrap();
        assert_ne!(a, b);
        assert_eq!(b.parent(), Some(root.as_path()));
        let _ = std::fs::remove_dir_all(&root);
    }
}
