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
    Hr,
    Dt,
    Dd,
    Aside,
    Section,
    Div,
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
    Dl,
    Glossary,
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
    #[serde(default, skip_serializing_if = "StructuralEvidence::is_empty")]
    pub evidence: StructuralEvidence,
    pub previous: Option<ContextBlock>,
    pub next: Option<ContextBlock>,
}

/// Normalized EPUB type or ARIA document role of the candidate itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoteRole {
    Footnote,
    Endnote,
    Footnotes,
    Endnotes,
}

/// Optional signals supplied by the document reader, never inferred from class names.
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StructuralEvidence {
    /// The next paragraph was independently recognized as a heading.
    pub next_heading: bool,
    pub page_marker: bool,
    /// Dimensions of a standalone image in CSS pixels.
    pub image_px: Option<[u32; 2]>,
    /// Explicit vertical space, independent of ordinary paragraph defaults.
    pub authored_spacing: bool,
    pub aria_hidden: bool,
    pub visible_border: bool,
    /// Non-text content such as embedded media.
    pub embedded_content: bool,
    pub note_role: Option<NoteRole>,
    /// An incoming noteref resolves to this specific block.
    pub note_target: bool,
    /// A link in the block resolves back to the referring marker.
    pub backlink: bool,
}
impl StructuralEvidence {
    fn is_empty(&self) -> bool {
        self == &Self::default()
    }
}
