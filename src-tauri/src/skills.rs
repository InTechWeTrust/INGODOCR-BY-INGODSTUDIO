// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Skills GODO can read, as in INGODVDO: folders with a `SKILL.md` (front matter `name` and `description`) and
//! optional reference files, kept in `<data>\skills`. A skill is installed from a `.skill` / `.zip` archive or a
//! folder, and uninstalled to the Recycle Bin (Android: deleted).
//!
//! One skill is installed by default: INGODOCR's own `ingodocr-workflow` (the order of operations and the house
//! rules), shipped inside the app from `skills/ingodocr-workflow`. It is offered once, so one the person
//! uninstalled stays uninstalled, and an installed copy is brought up to the version this app carries.

use anyhow::{Context, Result, ensure};
use serde::Serialize;
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

const MAX_FILES: usize = 200;
const MAX_BYTES: u64 = 20 * 1024 * 1024;
const READ_LIMIT: u64 = 256 * 1024;
const OFFERED: &str = ".defaults-offered";

/// INGODOCR's own skills: (name, [(path inside the skill, text)]).
const BUNDLED: &[(&str, &[(&str, &str)])] =
    &[("ingodocr-workflow", &[("SKILL.md", include_str!("../../skills/ingodocr-workflow/SKILL.md"))])];

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Skill {
    pub name: String,
    pub description: String,
    pub files: Vec<String>,
    pub bytes: u64,
    pub default: bool,
}

pub fn folder() -> Result<PathBuf> {
    let dir = crate::store::data_dir().join("skills");
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn list() -> Result<Vec<Skill>> {
    list_in(&folder()?)
}

fn list_in(root: &Path) -> Result<Vec<Skill>> {
    let mut skills = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if !entry.file_type()?.is_dir() || name.starts_with('.') || !path.join("SKILL.md").is_file() {
            continue;
        }
        let text = fs::read_to_string(path.join("SKILL.md")).unwrap_or_default();
        let (_, description) = front_matter(&text);
        let mut files = Vec::new();
        let mut bytes = 0;
        walk(&path, &path, &mut files, &mut bytes)?;
        files.sort();
        skills.push(Skill { default: is_default(&name), name, description, files, bytes });
    }
    skills.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(skills)
}

fn walk(root: &Path, dir: &Path, files: &mut Vec<String>, bytes: &mut u64) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            walk(root, &entry.path(), files, bytes)?;
        } else if kind.is_file() {
            *bytes += entry.metadata()?.len();
            files.push(entry.path().strip_prefix(root)?.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(())
}

/// `name` and `description` from the YAML front matter, read line by line.
fn front_matter(text: &str) -> (String, String) {
    let mut name = String::new();
    let mut description = String::new();
    let mut lines = text.lines();
    if lines.next().map(str::trim) != Some("---") {
        return (name, description);
    }
    for line in lines {
        if line.trim() == "---" {
            break;
        }
        if let Some(v) = line.strip_prefix("name:") {
            name = unquote(v);
        } else if let Some(v) = line.strip_prefix("description:") {
            description = unquote(v);
        }
    }
    (name, description)
}

fn unquote(v: &str) -> String {
    v.trim().trim_matches('"').trim_matches('\'').trim().to_owned()
}

fn valid_name(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
        && !name.starts_with(['-', '_'])
}

/// A safe relative path inside a skill: no drive, root, `..` or empty parts.
fn inner_path(relative: &str) -> Option<PathBuf> {
    let mut clean = PathBuf::new();
    for part in Path::new(relative.trim_start_matches("./")).components() {
        match part {
            Component::Normal(p) => clean.push(p),
            Component::CurDir => {}
            _ => return None,
        }
    }
    (!clean.as_os_str().is_empty()).then_some(clean)
}

/// Files of one skill, already read into memory and checked.
struct Bundle {
    name: String,
    files: Vec<(PathBuf, Vec<u8>)>,
}

impl Bundle {
    fn new(files: Vec<(String, Vec<u8>)>) -> Result<Self> {
        ensure!(!files.is_empty(), "The skill has no files");
        ensure!(files.len() <= MAX_FILES, "A skill can hold at most {MAX_FILES} files");
        let total: u64 = files.iter().map(|(_, b)| b.len() as u64).sum();
        ensure!(total <= MAX_BYTES, "A skill can hold at most 20 MiB");
        // Archives hold SKILL.md either at the top or inside one folder.
        let prefix = files
            .iter()
            .filter_map(|(path, _)| path.strip_suffix("SKILL.md"))
            .min_by_key(|p| p.len())
            .context("No SKILL.md in this skill")?
            .to_owned();
        ensure!(
            prefix.is_empty() || (prefix.ends_with('/') && !prefix[..prefix.len() - 1].contains('/')),
            "SKILL.md must be at the top of the skill or of its one folder"
        );
        let mut kept = Vec::new();
        let mut text = String::new();
        for (path, bytes) in files {
            let Some(rest) = path.strip_prefix(&prefix) else { continue };
            let inner = inner_path(rest).with_context(|| format!("Unsafe path in skill: {path}"))?;
            if rest == "SKILL.md" {
                text = String::from_utf8(bytes.clone()).context("SKILL.md must be UTF-8 text")?;
            }
            kept.push((inner, bytes));
        }
        let (declared, _) = front_matter(&text);
        let name = if valid_name(&declared) { declared } else { prefix.trim_end_matches('/').to_ascii_lowercase() };
        ensure!(valid_name(&name), "Skill names use a-z, 0-9, - and _ (got \"{name}\")");
        Ok(Self { name, files: kept })
    }

    fn install(self, root: &Path) -> Result<String> {
        let staging = root.join(format!(".installing-{}", self.name));
        if staging.exists() {
            fs::remove_dir_all(&staging)?;
        }
        for (path, bytes) in &self.files {
            let target = staging.join(path);
            fs::create_dir_all(target.parent().context("bad path")?)?;
            fs::write(&target, bytes)?;
        }
        let target = root.join(&self.name);
        if target.exists() {
            to_recycle_bin(&target)
                .or_else(|_| fs::remove_dir_all(&target).map_err(anyhow::Error::from))
                .context("Could not replace the installed copy")?;
        }
        fs::rename(&staging, &target)?;
        Ok(self.name)
    }
}

#[cfg(windows)]
fn to_recycle_bin(path: &Path) -> Result<()> {
    trash::delete(path).map_err(anyhow::Error::from)
}

#[cfg(not(windows))]
fn to_recycle_bin(path: &Path) -> Result<()> {
    fs::remove_dir_all(path).map_err(anyhow::Error::from)
}

fn is_default(name: &str) -> bool {
    BUNDLED.iter().any(|(n, _)| *n == name)
}

fn read_zip(reader: impl Read + std::io::Seek) -> Result<Vec<(String, Vec<u8>)>> {
    let mut archive = zip::ZipArchive::new(reader).context("Not a .skill or .zip archive")?;
    ensure!(archive.len() <= MAX_FILES * 2, "Too many entries in the archive");
    let mut files = Vec::new();
    let mut total = 0u64;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        let name = entry
            .enclosed_name()
            .with_context(|| format!("Unsafe path in archive entry {i}"))?
            .to_string_lossy()
            .replace('\\', "/");
        let mut bytes = Vec::new();
        (&mut entry).take(MAX_BYTES + 1 - total).read_to_end(&mut bytes)?;
        total += bytes.len() as u64;
        ensure!(total <= MAX_BYTES, "A skill can hold at most 20 MiB");
        files.push((name, bytes));
    }
    Ok(files)
}

fn read_folder(dir: &Path) -> Result<Vec<(String, Vec<u8>)>> {
    let mut names = Vec::new();
    let mut bytes = 0;
    walk(dir, dir, &mut names, &mut bytes)?;
    ensure!(bytes <= MAX_BYTES, "A skill can hold at most 20 MiB");
    ensure!(names.len() <= MAX_FILES, "A skill can hold at most {MAX_FILES} files");
    names.into_iter().map(|n| Ok((n.clone(), fs::read(dir.join(&n))?))).collect()
}

/// Installs a skill from a `.skill` / `.zip` file or a folder; returns its name.
pub fn install_from(source: &Path) -> Result<String> {
    let files = if source.is_dir() { read_folder(source)? } else { read_zip(fs::File::open(source)?)? };
    Bundle::new(files)?.install(&folder()?)
}

/// Installs a skill from an archive's bytes (Android's picker gives bytes).
pub fn install_bytes(bytes: &[u8]) -> Result<String> {
    Bundle::new(read_zip(std::io::Cursor::new(bytes))?)?.install(&folder()?)
}

pub fn uninstall(name: &str) -> Result<()> {
    ensure!(valid_name(name), "Unknown skill");
    let path = folder()?.join(name);
    ensure!(path.join("SKILL.md").is_file(), "Skill \"{name}\" is not installed");
    to_recycle_bin(&path).context("Could not move the skill to the Recycle Bin")
}

/// Text of `SKILL.md` or of one file inside a skill, for GODO.
pub fn read(name: &str, file: Option<&str>) -> Result<String> {
    ensure!(valid_name(name), "Unknown skill \"{name}\"");
    let root = folder()?;
    let dir = root.join(name);
    ensure!(dir.join("SKILL.md").is_file(), "Skill \"{name}\" is not installed");
    let relative = inner_path(file.unwrap_or("SKILL.md")).context("Unsafe file path")?;
    let path = dir.join(relative);
    ensure!(
        path.is_file(),
        "No such file in {name}. Files: {}",
        list_in(&root)?.into_iter().find(|s| s.name == name).map(|s| s.files.join(", ")).unwrap_or_default()
    );
    let mut text = String::new();
    fs::File::open(&path)?.take(READ_LIMIT).read_to_string(&mut text).context("Not a text file")?;
    Ok(text)
}

/// `name: description` lines for GODO's instructions.
pub fn summary() -> String {
    list()
        .map(|skills| {
            skills
                .iter()
                .map(|s| format!("- {}: {} (files: {})", s.name, s.description, s.files.join(", ")))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

/// The `version:` line of a skill's SKILL.md (empty when it has none).
fn version_of(text: &str) -> String {
    let mut lines = text.lines();
    if lines.next().map(str::trim) != Some("---") {
        return String::new();
    }
    lines.take_while(|l| l.trim() != "---").find_map(|l| l.strip_prefix("version:")).map(unquote).unwrap_or_default()
}

fn offered(root: &Path) -> Vec<String> {
    fs::read_to_string(root.join(OFFERED))
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect()
}

fn bundled(files: &[(&str, &str)]) -> Result<Bundle> {
    Bundle::new(files.iter().map(|(p, t)| ((*p).to_owned(), t.as_bytes().to_vec())).collect())
}

/// The built-in skills: install those not offered yet (`all` installs every missing one), and bring an installed
/// copy up to the version this app carries. Returns the names written.
fn install_bundled(root: &Path, all: bool) -> Result<Vec<String>> {
    let done = offered(root);
    let mut written = Vec::new();
    for (name, files) in BUNDLED {
        let installed = fs::read_to_string(root.join(name).join("SKILL.md")).ok();
        let shipped = files.iter().find(|(p, _)| *p == "SKILL.md").map(|(_, t)| version_of(t)).unwrap_or_default();
        let wanted = match &installed {
            None => all || !done.iter().any(|n| n == name),
            Some(text) => version_of(text) != shipped,
        };
        if wanted {
            written.push(bundled(files)?.install(root)?);
        }
    }
    let mut all_offered = done;
    for (name, _) in BUNDLED {
        if !all_offered.iter().any(|n| n == name) {
            all_offered.push((*name).to_owned());
        }
    }
    fs::write(root.join(OFFERED), all_offered.join("\n") + "\n")?;
    Ok(written)
}

/// Installs the default skills that are missing (the button in Settings).
pub fn install_defaults() -> Result<Vec<String>> {
    install_bundled(&folder()?, true)
}

/// Every start: a default skill is offered once; an installed one is updated to the version this app carries.
pub fn first_start() {
    if let Err(e) = folder().and_then(|root| install_bundled(&root, false)) {
        eprintln!("Built-in skills not installed: {e:#}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(list: &[(&str, &str)]) -> Vec<(String, Vec<u8>)> {
        list.iter().map(|(p, t)| ((*p).to_owned(), t.as_bytes().to_vec())).collect()
    }

    const MD: &str = "---\nname: notes\ndescription: Notes.\nversion: 1.0.0\n---\n# Notes\n";

    #[test]
    fn bundles_check_their_paths_and_names() {
        assert_eq!(Bundle::new(files(&[("SKILL.md", MD), ("references/a.txt", "a")])).unwrap().name, "notes");
        let nested = Bundle::new(files(&[("Folder/SKILL.md", MD), ("Folder/references/a.txt", "a")])).unwrap();
        assert_eq!(nested.files.len(), 2);
        assert!(Bundle::new(files(&[("a/b/SKILL.md", MD)])).is_err());
        assert!(Bundle::new(files(&[("SKILL.md", MD), ("../evil.txt", "x")])).is_err());
        assert!(Bundle::new(files(&[("Bad Name!/SKILL.md", "# no front matter")])).is_err());
        assert_eq!(version_of(MD), "1.0.0");
    }

    #[test]
    fn the_built_in_skill_is_whole() {
        for (name, files) in BUNDLED {
            let b = bundled(files).unwrap();
            assert_eq!(&b.name, name);
            let md = files.iter().find(|(p, _)| *p == "SKILL.md").unwrap().1;
            assert!(!version_of(md).is_empty(), "{name} has a version");
            assert!(!front_matter(md).1.is_empty(), "{name} has a description");
        }
    }

    #[test]
    fn install_offers_once_and_updates() {
        let root = std::env::temp_dir().join(format!("ingodocr-skills-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        assert_eq!(install_bundled(&root, false).unwrap(), vec!["ingodocr-workflow".to_string()]);
        assert!(install_bundled(&root, false).unwrap().is_empty());
        fs::remove_dir_all(root.join("ingodocr-workflow")).unwrap();
        assert!(install_bundled(&root, false).unwrap().is_empty(), "an uninstalled default stays out");
        assert_eq!(install_bundled(&root, true).unwrap().len(), 1);
        let md = root.join("ingodocr-workflow").join("SKILL.md");
        fs::write(&md, "---\nname: ingodocr-workflow\ndescription: x\nversion: 0.0.1\n---\n").unwrap();
        assert_eq!(install_bundled(&root, false).unwrap().len(), 1, "an older copy is updated");
        assert_eq!(list_in(&root).unwrap().len(), 1);
        let _ = fs::remove_dir_all(&root);
    }
}
