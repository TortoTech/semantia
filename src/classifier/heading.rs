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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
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

mod graph;
pub use graph::{ENTRY, LIMITS, Limits, NODES, Node, Rule, Step, Target};

impl HeadingClassifier {
    pub fn explain(&self, block: &Block) -> Decision {
        graph::walk(block, None)
    }

    /// Collect only the conditions actually visited, in execution order.
    pub fn trace(&self, block: &Block) -> (Decision, Vec<Step>) {
        let mut steps = Vec::new();
        let outcome = graph::walk(block, Some(&mut steps));
        (outcome, steps)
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
