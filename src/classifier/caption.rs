//! Classify a single candidate with its nearest effective neighbors.
//! This does not classify the contents of a preformatted block as code.
use crate::{Alignment, Classifier};
use serde::{Deserialize, Serialize};

mod graph;
pub use graph::{ENTRY, LIMITS, NODES, Node, Rule, Step, Target};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CaptionTag {
    P,
    H1,
    H2,
    H3,
    H4,
    H5,
    H6,
    Figcaption,
    Caption,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NeighborTag {
    P,
    Img,
    Table,
    Pre,
    Code,
    Blockquote,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Neighbor {
    pub tag: NeighborTag,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptionInput {
    pub tag: CaptionTag,
    pub text: String,
    pub bold_ratio: f32,
    pub font_size_ratio: f32,
    pub alignment: Alignment,
    pub toc_match: bool,
    pub previous: Option<Neighbor>,
    pub next: Option<Neighbor>,
    /// The candidate and its adjacent image share an authored figure container.
    #[serde(default)]
    pub shared_figure: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptionRole {
    FigureCaption,
    TableCaption,
    ListingCaption,
    GenericCaption,
    NotCaption,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Decision {
    pub role: CaptionRole,
    pub rules: &'static [&'static str],
}

pub struct CaptionClassifier;

impl Classifier for CaptionClassifier {
    type Input = CaptionInput;
    type Prediction = CaptionRole;
    fn classify(&self, input: &CaptionInput) -> CaptionRole {
        self.explain(input).role
    }
}
impl CaptionClassifier {
    pub fn explain(&self, input: &CaptionInput) -> Decision {
        graph::walk(input, None)
    }
    pub fn trace(&self, input: &CaptionInput) -> (Decision, Vec<Step>) {
        let mut steps = Vec::new();
        let decision = graph::walk(input, Some(&mut steps));
        (decision, steps)
    }
}

impl CaptionInput {
    fn adjacent(&self, role: CaptionRole) -> bool {
        use NeighborTag::*;
        [self.previous, self.next].into_iter().flatten().any(|n| {
            matches!(
                (role, n.tag),
                (CaptionRole::FigureCaption, Img)
                    | (CaptionRole::TableCaption, Table)
                    | (CaptionRole::ListingCaption, Pre | Code | Blockquote)
            )
        })
    }
}

struct Label<'a> {
    role: CaptionRole,
    prefix: &'a str,
    suffix: &'a str,
}

// Parse only a leading label. The period after a number can also be a title separator.
fn numbered_label(text: &str) -> Option<Label<'_>> {
    use CaptionRole::*;
    let (prefix, role) = [
        ("figure", FigureCaption),
        ("fig.", FigureCaption),
        ("fig", FigureCaption),
        ("图", FigureCaption),
        ("圖", FigureCaption),
        ("table", TableCaption),
        ("表格", TableCaption),
        ("表", TableCaption),
        ("listing", ListingCaption),
        ("代码清单", ListingCaption),
        ("程式碼清單", ListingCaption),
    ]
    .into_iter()
    .find(|(s, _)| {
        text.get(..s.len())
            .is_some_and(|t| t.eq_ignore_ascii_case(s))
    })?;
    let digits = |c: char| {
        c.is_ascii_digit() || "０１２３４５６７８９〇零一二三四五六七八九十百".contains(c)
    };
    let mut rest = text[prefix.len()..].trim_start();
    if !rest.starts_with(digits) {
        return None;
    }
    rest = rest.trim_start_matches(digits);
    while let Some(part) = rest.strip_prefix(['.', '-', '–', '．']) {
        if !part.starts_with(digits) {
            break;
        }
        rest = part.trim_start_matches(digits);
    }
    Some(Label {
        role,
        prefix: &text[..text.len() - rest.len()],
        suffix: rest,
    })
}

fn prose_reference(suffix: &str) -> bool {
    let s = suffix.trim_start();
    if s.is_empty() || s.starts_with([':', '：', '.', '—', '–', '-']) {
        return false;
    }
    if s.starts_with([',', '，'])
        || [
            "中的",
            "中所",
            "所示",
            "展示了",
            "说明了",
            "给出",
            "列出",
            "概括了",
            "显示",
            "是",
            "为",
        ]
        .iter()
        .any(|cue| s.starts_with(cue))
    {
        return true;
    }
    let word = s
        .split(|c: char| !c.is_ascii_alphabetic())
        .next()
        .unwrap_or("");
    [
        "shows",
        "illustrates",
        "summarizes",
        "depicts",
        "lists",
        "presents",
        "demonstrates",
        "contains",
        "describes",
        "provides",
        "gives",
        "compares",
        "uses",
        "is",
        "was",
        "has",
        "can",
        "in",
    ]
    .iter()
    .any(|cue| word.eq_ignore_ascii_case(cue))
}

fn credit(text: &str) -> bool {
    text.starts_with('©')
        || [
            "source",
            "sources",
            "credit",
            "credits",
            "来源",
            "资料来源",
            "图片来源",
            "数据来源",
            "圖源",
            "图源",
            "來源",
            "版权",
            "注",
            "注释",
            "note",
            "notes",
        ]
        .iter()
        .any(|prefix| {
            text.get(..prefix.len())
                .is_some_and(|s| s.eq_ignore_ascii_case(prefix))
                && text[prefix.len()..].trim_start().starts_with([':', '：'])
        })
}
