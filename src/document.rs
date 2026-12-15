//! Source evidence for classification before layout changes.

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

/// Structural evidence for a candidate and its immediate reading-order neighbors.
/// Insets are whole-block start margins and padding in CSS pixels, never text-indent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PassageTag {
    P,
    Li,
    Cite,
    Blockquote,
    Code,
    Pre,
    H1,
    H2,
    H3,
    H4,
    H5,
    H6,
    Img,
    Table,
    Figcaption,
    Caption,
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Container {
    #[default]
    Body,
    Ol,
    Ul,
    Blockquote,
    Figure,
    Table,
    Nav,
    Notes,
    References,
    Pre,
}

fn left() -> Alignment {
    Alignment::Left
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ContextBlock {
    pub tag: PassageTag,
    #[serde(default)]
    pub text: String,
    #[serde(default = "left")]
    pub alignment: Alignment,
    #[serde(default)]
    pub inset_px: f32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Passage {
    pub tag: PassageTag,
    pub text: String,
    #[serde(default)]
    pub container: Container,
    #[serde(default = "left")]
    pub alignment: Alignment,
    #[serde(default)]
    pub inset_px: f32,
    #[serde(default)]
    pub toc_match: bool,
    /// True when the entire block is wrapped in code, not for inline snippets.
    #[serde(default)]
    pub code_content: bool,
    pub previous: Option<ContextBlock>,
    pub next: Option<ContextBlock>,
}
