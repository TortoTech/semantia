//! The classifier and report generator share this ordered, forward-only graph.
use super::{Alignment, Block, Decision, Role, Tag, caption_or_credit, uppercase_label};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Rule {
    Empty,
    NativeHeading,
    TocMatch,
    CaptionOrCredit,
    SentenceEnding,
    TooLong,
    NonTitleTextOrSize,
    CenteredBold,
    LargerFont,
    NextProse,
    Uppercase,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    Next(Rule),
    End(Decision),
}

#[derive(Serialize)]
pub struct Limits {
    pub han_length: usize,
    pub length: usize,
    pub words: usize,
    pub min_size: f32,
    pub bold: f32,
    pub large_size: f32,
    pub endings: &'static [char],
}

pub const LIMITS: Limits = Limits {
    han_length: 48,
    length: 120,
    words: 20,
    min_size: 0.9,
    bold: 0.9,
    large_size: 1.1,
    endings: &['.', '。', '．', '!', '！', ';', '；', '…'],
};

type Predicate = fn(&Block, &str, Recorder) -> bool;

#[derive(Serialize)]
pub struct Node {
    pub id: Rule,
    pub yes: Target,
    pub no: Target,
    pub line: u32,
    #[serde(skip)]
    test: Predicate,
}

#[derive(Debug, Serialize)]
pub struct Step {
    pub rule: Rule,
    pub matched: bool,
    pub actual: Value,
}

const fn paragraph(rules: &'static [&'static str]) -> Target {
    Target::End(Decision {
        role: Role::Paragraph,
        rules,
    })
}

const fn heading(rules: &'static [&'static str]) -> Target {
    Target::End(Decision {
        role: Role::Heading,
        rules,
    })
}

#[track_caller]
const fn node(id: Rule, yes: Target, no: Target, test: Predicate) -> Node {
    Node {
        id,
        yes,
        no,
        test,
        line: std::panic::Location::caller().line(),
    }
}

// The observation is lazy. Normal classification never constructs JSON or a trace.
struct Recorder<'a> {
    rule: Rule,
    steps: Option<&'a mut Vec<Step>>,
}

impl Recorder<'_> {
    fn check(self, matched: bool, observe: impl FnOnce() -> Value) -> bool {
        if let Some(steps) = self.steps {
            steps.push(Step {
                rule: self.rule,
                matched,
                actual: observe(),
            });
        }
        matched
    }
}

use Rule::*;
use Target::Next;
pub const ENTRY: Rule = Empty;
pub static NODES: &[Node] = &[
    node(
        Empty,
        paragraph(&["empty"]),
        Next(NativeHeading),
        |_, t, trace| trace.check(t.is_empty(), || json!({"length": t.chars().count()})),
    ),
    node(
        NativeHeading,
        heading(&["native_heading"]),
        Next(TocMatch),
        |b, _, trace| trace.check(b.tag != Tag::P, || json!({"tag": b.tag})),
    ),
    node(
        TocMatch,
        heading(&["toc_match"]),
        Next(CaptionOrCredit),
        |b, _, trace| trace.check(b.toc_match, || json!({"toc_match": b.toc_match})),
    ),
    node(
        CaptionOrCredit,
        paragraph(&["caption_or_credit"]),
        Next(SentenceEnding),
        |_, t, trace| {
            trace.check(
                caption_or_credit(t),
                || json!({"prefix": t.chars().take(16).collect::<String>()}),
            )
        },
    ),
    node(
        SentenceEnding,
        paragraph(&["sentence_ending"]),
        Next(TooLong),
        |_, t, trace| {
            trace.check(
                t.ends_with(LIMITS.endings),
                || json!({"last": t.chars().last()}),
            )
        },
    ),
    node(
        TooLong,
        paragraph(&["too_long"]),
        Next(NonTitleTextOrSize),
        |_, t, trace| {
            let has_han = t.chars().any(|c| matches!(c, '\u{3400}'..='\u{9fff}'));
            let max_length = if has_han {
                LIMITS.han_length
            } else {
                LIMITS.length
            };
            let length = t.chars().filter(|c| !c.is_whitespace()).count();
            let words = t.split_whitespace().count();
            let max_words = LIMITS.words;
            trace.check(length > max_length || words > max_words, || { json!({
                    "length": length, "max_length": max_length, "words": words, "max_words": max_words
                }) })
        },
    ),
    node(
        NonTitleTextOrSize,
        paragraph(&["non_title_text_or_size"]),
        Next(CenteredBold),
        |b, t, trace| {
            let letters = t.chars().any(char::is_alphabetic);
            let min_size = LIMITS.min_size;
            trace.check(!letters || b.font_size_ratio < min_size, || {
                json!({
                    "letters": letters, "size": b.font_size_ratio, "min_size": min_size
                })
            })
        },
    ),
    node(
        CenteredBold,
        Next(LargerFont),
        Next(Uppercase),
        |b, _, trace| {
            let min_bold = LIMITS.bold;
            trace.check(
                b.alignment == Alignment::Center && b.bold_ratio >= min_bold,
                || {
                    json!({
                        "alignment": b.alignment, "bold": b.bold_ratio, "min_bold": min_bold
                    })
                },
            )
        },
    ),
    node(
        LargerFont,
        heading(&["short_text", "bold", "centered", "larger_font"]),
        Next(NextProse),
        |b, _, trace| {
            let min_size = LIMITS.large_size;
            trace.check(b.font_size_ratio >= min_size, || {
                json!({
                    "size": b.font_size_ratio, "min_size": min_size
                })
            })
        },
    ),
    node(
        NextProse,
        heading(&["short_text", "bold", "centered", "next_prose"]),
        paragraph(&["insufficient_evidence"]),
        |b, _, trace| {
            trace.check(
                b.next_is_prose,
                || json!({"next_is_prose": b.next_is_prose}),
            )
        },
    ),
    node(
        Uppercase,
        heading(&["short_text", "uppercase", "next_prose"]),
        paragraph(&["insufficient_evidence"]),
        |b, t, trace| {
            let uppercase = b.next_is_prose.then(|| uppercase_label(t));
            trace.check(uppercase == Some(true), || {
                json!({
                    "next_is_prose": b.next_is_prose, "uppercase": uppercase
                })
            })
        },
    ),
];

pub(super) fn walk(block: &Block, mut trace: Option<&mut Vec<Step>>) -> Decision {
    let text = block.text.trim();
    let mut rule = ENTRY;
    loop {
        let node = &NODES[rule as usize];
        let matched = (node.test)(
            block,
            text,
            Recorder {
                rule,
                steps: trace.as_deref_mut(),
            },
        );
        match if matched { node.yes } else { node.no } {
            Target::Next(next) => rule = next,
            Target::End(decision) => return decision,
        }
    }
}
