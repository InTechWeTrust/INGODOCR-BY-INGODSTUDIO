// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! The language packs on the synthetic CJK pages in tests/fixtures (tools/make-fixtures.ps1, pages 9-12): character
//! error rate against the text drawn, and reading order (columns right to left for the page set vertically).
//! Needs the OpenThai pack and the language packs (INGODOCR_PACKS, see `ingod_engine::pack_dirs`; `cargo xtask
//! models <folder>` puts the files downloaded from each owner's page in place). Skipped (with a note) when they are not there.

use ingod_engine::{Device, Lang};
use std::path::Path;

fn edits(a: &[char], b: &[char]) -> usize {
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            cur[j + 1] = (prev[j] + usize::from(ca != cb)).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        prev = cur;
    }
    prev[b.len()]
}

/// Characters without any space: CJK has none between words, and line breaks are checked by order instead.
fn bare(s: &str) -> Vec<char> {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

const PAGES: [(Lang, &str, &[&str]); 4] = [
    (
        Lang::ZhJa,
        "cjk_zh.png",
        &[
            "本文件用于测试中文识别，包括简体字和数字。",
            "会议时间：2026年12月15日 上午9点30分。",
            "請攜帶身分證明文件，並提前十分鐘到達會場。",
            "联系电话：010-1234-5678，邮箱 info@example.com",
        ],
    ),
    (
        Lang::ZhJa,
        "cjk_ja.png",
        &[
            "この書類は日本語の文字認識を試すためのものです。",
            "ひらがな、カタカナ、漢字が混ざった文章を読みます。",
            "受付時間は午前9時から午後5時までです。",
            "お問い合わせは03-1234-5678までご連絡ください。",
        ],
    ),
    (
        Lang::ZhJa,
        "cjk_ja_vertical.png",
        &["縦書きの文章を読む試験です", "列は右から左へ進みます", "最後の列はここで終わります"],
    ),
    (
        Lang::Ko,
        "cjk_ko.png",
        &[
            "이 문서는 한국어 문자 인식을 시험하기 위한 것입니다.",
            "회의는 2026년 12월 15일 오전 9시 30분에 시작합니다.",
            "신분증을 지참하시고 십 분 전까지 도착해 주세요.",
            "문의 전화: 02-1234-5678, 이메일 info@example.com",
        ],
    ),
];

#[test]
fn packs_read_cjk_pages() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures");
    for lang in [Lang::ZhJa, Lang::Ko] {
        if ingod_engine::find_openthai().is_none() || ingod_engine::find_pack(lang).is_none() {
            eprintln!("cjk skipped: pack {} not found (cargo xtask models <folder>, then INGODOCR_PACKS)", lang.id());
            return;
        }
    }
    let mut worst = 0.0f64;
    for lang in [Lang::ZhJa, Lang::Ko] {
        let engine = ingod_engine::open(lang, ingod_onnx::threads(8), Device::Cpu).expect("open pack");
        for (_, file, want) in PAGES.iter().filter(|p| p.0 == lang) {
            let img = ingod_imaging::load(&root.join(file)).expect("fixture");
            let read = engine.read(&img).expect("read");
            let got: Vec<String> = read.lines.iter().map(|l| l.text.clone()).collect();
            let (g, w) = (bare(&got.concat()), bare(&want.concat()));
            let cer = edits(&g, &w) as f64 / w.len() as f64;
            eprintln!(
                "{file}: CER {:.3}, {} lines, rotation {}\n  {}",
                cer,
                got.len(),
                read.rotation,
                got.join("\n  ")
            );
            assert_eq!(read.rotation, 0, "{file}: page must not be turned");
            assert_eq!(got.len(), want.len(), "{file}: one reading per line or column");
            for (n, (g, w)) in got.iter().zip(want.iter()).enumerate() {
                let (g, w) = (bare(g), bare(w));
                assert!(
                    edits(&g, &w) * 4 <= w.len(),
                    "{file}: line {n} out of order or unreadable: {}",
                    g.iter().collect::<String>()
                );
            }
            worst = worst.max(cer);
        }
    }
    assert!(worst <= 0.05, "worst page CER {worst:.3} is above 5 %");
}
