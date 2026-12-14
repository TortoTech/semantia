//! Source evidence for a single heading decision, before layout changes.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tag {
    P,
    H1,
    H2,
    H3,
    H4,
    H5,
    H6,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Alignment {
    Left,
    Center,
    Right,
    Justify,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Block {
    pub tag: Tag,
    pub text: String,
    /// Fraction of visible text in bold, from zero to one.
    pub bold_ratio: f32,
    /// Block font size divided by the surrounding body font size.
    pub font_size_ratio: f32,
    pub alignment: Alignment,
    /// Both the TOC destination and the normalized label match this block.
    pub toc_match: bool,
    pub next_is_prose: bool,
}
