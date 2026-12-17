// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! The one thing read from a PaddleX inference.yml: PostProcess.character_dict, a block list of one-character
//! scalars (plain, 'single quoted' or "double quoted").

use anyhow::{Result, bail};

/// The characters of `character_dict`, in order.
pub fn character_dict(yml: &str) -> Result<Vec<String>> {
    let mut lines = yml.lines();
    let mut indent = None;
    for line in lines.by_ref() {
        if line.trim_end() == "character_dict:"
            || line.trim_start().starts_with("character_dict:") && line.trim_end().ends_with(':')
        {
            indent = Some(line.len() - line.trim_start().len());
            break;
        }
    }
    let Some(indent) = indent else { bail!("no character_dict in inference.yml") };
    let mut out = Vec::new();
    for line in lines {
        // YAML indentation and separators are ASCII spaces; U+3000 and other Unicode spaces are characters here
        let rest = line.trim_start_matches(' ');
        let lead = line.len() - rest.len();
        if !rest.starts_with("- ") && rest != "-" {
            if rest.is_empty() {
                continue;
            }
            if lead <= indent {
                break;
            }
            bail!("unexpected line in character_dict: {line}");
        }
        out.push(scalar(rest[1..].trim_start_matches([' ', '\t']).trim_end_matches(['\r']))?);
    }
    Ok(out)
}

fn scalar(s: &str) -> Result<String> {
    if let Some(body) = s.strip_prefix('\'') {
        let Some(body) = body.strip_suffix('\'') else { bail!("unclosed quote: {s}") };
        return Ok(body.replace("''", "'"));
    }
    if let Some(body) = s.strip_prefix('"') {
        let Some(body) = body.strip_suffix('"') else { bail!("unclosed quote: {s}") };
        return unescape(body);
    }
    Ok(s.trim_end_matches([' ', '\t']).to_string())
}

fn unescape(s: &str) -> Result<String> {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let hex = |it: &mut std::str::Chars, n: usize| -> Result<char> {
            let h: String = it.take(n).collect();
            u32::from_str_radix(&h, 16).ok().and_then(char::from_u32).ok_or_else(|| anyhow::anyhow!("bad escape \\{h}"))
        };
        match it.next() {
            Some('0') => out.push('\0'),
            Some('a') => out.push('\u{7}'),
            Some('b') => out.push('\u{8}'),
            Some('t') | Some('\t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('v') => out.push('\u{b}'),
            Some('f') => out.push('\u{c}'),
            Some('r') => out.push('\r'),
            Some('e') => out.push('\u{1b}'),
            Some(' ') => out.push(' '),
            Some('"') => out.push('"'),
            Some('/') => out.push('/'),
            Some('\\') => out.push('\\'),
            Some('N') => out.push('\u{85}'),
            Some('_') => out.push('\u{a0}'),
            Some('L') => out.push('\u{2028}'),
            Some('P') => out.push('\u{2029}'),
            Some('x') => out.push(hex(&mut it, 2)?),
            Some('u') => out.push(hex(&mut it, 4)?),
            Some('U') => out.push(hex(&mut it, 8)?),
            other => bail!("bad escape \\{other:?}"),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_list() {
        let y = "PostProcess:\n  name: CTCLabelDecode\n  character_dict:\n  - '!'\n  - ''''\n  - $\n  - \"\\u3000\"\n  - 中\n  - \u{3000}\n  - ':'\nOther:\n  x: 1\n";
        assert_eq!(character_dict(y).unwrap(), vec!["!", "'", "$", "\u{3000}", "中", "\u{3000}", ":"]);
    }
}
