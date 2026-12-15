//! Conditions, branching and recorded observations share one execution path.
use super::{
    Alignment, CaptionInput, CaptionRole::*, CaptionTag, Decision, Label, credit, numbered_label,
    prose_reference,
};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Rule {
    Empty,
    NativeTable,
    NativeFigure,
    NativeGeneric,
    HeadingOrToc,
    Credit,
    Numbered,
    MissingImage,
    StrongAssociation,
    ProseReference,
    WrongObject,
    TableLabel,
    ListingLabel,
}
#[derive(Serialize)]
pub struct Limits {
    pub max_unlabelled: usize,
    pub small_size: f32,
}
pub const LIMITS: Limits = Limits {
    max_unlabelled: 80,
    small_size: 0.95,
};

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    Next(Rule),
    End(Decision),
}

#[derive(Serialize)]
pub struct Node {
    pub id: Rule,
    pub yes: Target,
    pub no: Target,
    pub line: u32,
    #[serde(skip)]
    test: fn(&Context, Recorder) -> bool,
}
#[derive(Debug, Serialize)]
pub struct Step {
    pub rule: Rule,
    pub matched: bool,
    pub actual: Value,
}

struct Context<'a> {
    block: &'a CaptionInput,
    text: &'a str,
    label: Option<Label<'a>>,
}
impl Context<'_> {
    fn label(&self) -> &Label<'_> {
        self.label
            .as_ref()
            .expect("only the numbered branch reads a label")
    }
    fn adjacent(&self) -> Value {
        json!({"previous":self.block.previous.map(|n|n.tag),"next":self.block.next.map(|n|n.tag)})
    }
}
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
#[track_caller]
const fn node(id: Rule, yes: Target, no: Target, test: fn(&Context, Recorder) -> bool) -> Node {
    Node {
        id,
        yes,
        no,
        test,
        line: std::panic::Location::caller().line(),
    }
}
const fn end(role: super::CaptionRole, rules: &'static [&'static str]) -> Target {
    Target::End(Decision { role, rules })
}
use Rule::*;
use Target::Next;
pub const ENTRY: Rule = Empty;
pub static NODES: &[Node] = &[
    node(
        Empty,
        end(NotCaption, &["empty"]),
        Next(NativeTable),
        |c, r| {
            r.check(
                c.text.is_empty(),
                || json!({"length":c.text.chars().count()}),
            )
        },
    ),
    node(
        NativeTable,
        end(TableCaption, &["native_table"]),
        Next(NativeFigure),
        |c, r| {
            r.check(
                c.block.tag == CaptionTag::Caption,
                || json!({"tag":c.block.tag}),
            )
        },
    ),
    node(
        NativeFigure,
        end(FigureCaption, &["native_figure"]),
        Next(NativeGeneric),
        |c, r| {
            r.check(
                c.block.tag == CaptionTag::Figcaption && c.block.adjacent(FigureCaption),
                || json!({"tag":c.block.tag,"image":c.block.adjacent(FigureCaption)}),
            )
        },
    ),
    node(
        NativeGeneric,
        end(GenericCaption, &["native_generic"]),
        Next(HeadingOrToc),
        |c, r| {
            r.check(
                c.block.tag == CaptionTag::Figcaption,
                || json!({"tag":c.block.tag}),
            )
        },
    ),
    node(
        HeadingOrToc,
        end(NotCaption, &["heading_or_toc"]),
        Next(Credit),
        |c, r| {
            r.check(
                c.block.tag != CaptionTag::P || c.block.toc_match,
                || json!({"tag":c.block.tag,"toc_match":c.block.toc_match}),
            )
        },
    ),
    node(
        Credit,
        end(NotCaption, &["credit"]),
        Next(Numbered),
        |c, r| {
            r.check(
                credit(c.text),
                || json!({"prefix":c.text.chars().take(16).collect::<String>()}),
            )
        },
    ),
    node(
        Numbered,
        Next(ProseReference),
        Next(MissingImage),
        |c, r| {
            r.check(
                c.label.is_some(),
                || json!({"label":c.label.as_ref().map(|l|l.prefix)}),
            )
        },
    ),
    node(
        MissingImage,
        end(NotCaption, &["missing_image"]),
        Next(StrongAssociation),
        |c, r| r.check(!c.block.adjacent(FigureCaption), || c.adjacent()),
    ),
    node(
        StrongAssociation,
        end(FigureCaption, &["strong_association"]),
        end(NotCaption, &["weak_association"]),
        |c, r| {
            let b = c.block;
            let length = c.text.chars().count();
            let styled = b.alignment == Alignment::Center && b.font_size_ratio <= LIMITS.small_size;
            let short = length <= LIMITS.max_unlabelled;
            let terminal = c.text.ends_with(['.', '。', '！', '？', '!', '?']);
            r.check(short && (b.shared_figure || (styled && !terminal)), || {
                json!({
                    "shared": b.shared_figure, "size": b.font_size_ratio,
                    "alignment": b.alignment, "length": length, "last": c.text.chars().last()
                })
            })
        },
    ),
    node(
        ProseReference,
        end(NotCaption, &["prose_reference"]),
        Next(WrongObject),
        |c, r| {
            r.check(
                prose_reference(c.label().suffix),
                || json!({"suffix":c.label().suffix.trim().chars().take(24).collect::<String>()}),
            )
        },
    ),
    node(
        WrongObject,
        end(NotCaption, &["wrong_object"]),
        Next(TableLabel),
        |c, r| {
            r.check(
                !c.block.adjacent(c.label().role),
                || json!({"label":c.label().prefix,"neighbors":c.adjacent()}),
            )
        },
    ),
    node(
        TableLabel,
        end(TableCaption, &["numbered", "matched_object", "table_label"]),
        Next(ListingLabel),
        |c, r| {
            r.check(
                c.label().role == TableCaption,
                || json!({"label":c.label().prefix}),
            )
        },
    ),
    node(
        ListingLabel,
        end(
            ListingCaption,
            &["numbered", "matched_object", "listing_label"],
        ),
        end(
            FigureCaption,
            &["numbered", "matched_object", "figure_label"],
        ),
        |c, r| {
            r.check(
                c.label().role == ListingCaption,
                || json!({"label":c.label().prefix}),
            )
        },
    ),
];

pub(super) fn walk(block: &CaptionInput, mut steps: Option<&mut Vec<Step>>) -> Decision {
    let text = block.text.trim();
    let context = Context {
        block,
        text,
        label: numbered_label(text),
    };
    let mut rule = ENTRY;
    loop {
        let n = &NODES[rule as usize];
        let matched = (n.test)(
            &context,
            Recorder {
                rule,
                steps: steps.as_deref_mut(),
            },
        );
        match if matched { n.yes } else { n.no } {
            Next(next) => rule = next,
            Target::End(outcome) => return outcome,
        }
    }
}
