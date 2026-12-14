//! Binary heading recognition. Author markup and a verified TOC match take
//! precedence over weaker typographic evidence.

use serde::{Deserialize, Serialize};

use crate::{Alignment, Block, Classifier, Tag};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Heading,
    Paragraph,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Decision {
    pub role: Role,
    pub rules: &'static [&'static str],
}

pub struct HeadingClassifier;

impl Classifier for HeadingClassifier {
    type Input = Block;
    type Prediction = Role;

    fn classify(&self, input: &Block) -> Role {
        self.explain(input).role
    }
}

impl HeadingClassifier {
    pub fn explain(&self, block: &Block) -> Decision {
        let heading = |rules| Decision {
            role: Role::Heading,
            rules,
        };
        let paragraph = |rules| Decision {
            role: Role::Paragraph,
            rules,
        };
        let text = block.text.trim();
        if text.is_empty() {
            return paragraph(&["empty"]);
        }
        if block.tag != Tag::P {
            return heading(&["native_heading"]);
        }
        if block.toc_match {
            return heading(&["toc_match"]);
        }
        if caption_or_credit(text) {
            return paragraph(&["caption_or_credit"]);
        }
        if text.ends_with(['.', '。', '．', '!', '！', ';', '；', '…']) {
            return paragraph(&["sentence_ending"]);
        }
        let has_han = text.chars().any(|c| matches!(c, '\u{3400}'..='\u{9fff}'));
        let max_length = if has_han { 48 } else { 120 };
        let length = text.chars().filter(|c| !c.is_whitespace()).count();
        if length > max_length || text.split_whitespace().count() > 20 {
            return paragraph(&["too_long"]);
        }
        if !text.chars().any(char::is_alphabetic) || block.font_size_ratio < 0.9 {
            return paragraph(&["non_title_text_or_size"]);
        }
        let centered = block.alignment == Alignment::Center;
        if centered && block.bold_ratio >= 0.9 {
            if block.font_size_ratio >= 1.1 {
                return heading(&["short_text", "bold", "centered", "larger_font"]);
            }
            if block.next_is_prose {
                return heading(&["short_text", "bold", "centered", "next_prose"]);
            }
        }
        if block.next_is_prose && uppercase_label(text) {
            return heading(&["short_text", "uppercase", "next_prose"]);
        }
        paragraph(&["insufficient_evidence"])
    }
}

fn caption_or_credit(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    if [
        "source:",
        "source：",
        "credit:",
        "来源",
        "资料来源",
        "图注",
        "表注",
    ]
    .iter()
    .any(|prefix| lower.starts_with(prefix))
    {
        return true;
    }
    ["figure", "fig.", "table", "listing", "图", "表", "代码清单"]
        .iter()
        .any(|prefix| {
            lower.strip_prefix(prefix).is_some_and(|suffix| {
                suffix
                    .trim_start()
                    .starts_with(|c: char| c.is_numeric() || "一二三四五六七八九十".contains(c))
            })
        })
}

fn uppercase_label(text: &str) -> bool {
    // Do not upgrade a lone acronym, catalog number or URL.
    text.split_whitespace().count() >= 2
        && text.chars().filter(|c| c.is_uppercase()).count() >= 3
        && text.chars().all(|c| {
            c.is_uppercase()
                || c.is_whitespace()
                || matches!(
                    c,
                    '-' | '–' | '—' | ':' | ',' | '\'' | '’' | '&' | '(' | ')'
                )
        })
}
