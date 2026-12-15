//! Shared forward-only decision graph for classifiers with sibling evidence.
use crate::{Passage, PassageTag};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Decision<R> {
    pub role: R,
    pub rules: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Target<R> {
    Next(&'static str),
    End(Decision<R>),
}

#[derive(Serialize)]
pub struct Node<R> {
    pub id: &'static str,
    pub yes: Target<R>,
    pub no: Target<R>,
    pub line: u32,
    #[serde(skip)]
    test: fn(&Passage, Recorder) -> bool,
}

#[derive(Debug, Serialize)]
pub struct Step {
    pub rule: &'static str,
    pub matched: bool,
    pub actual: Value,
}

pub(super) struct Recorder<'a> {
    rule: &'static str,
    steps: Option<&'a mut Vec<Step>>,
}
impl Recorder<'_> {
    pub(super) fn check(self, matched: bool, actual: impl FnOnce() -> Value) -> bool {
        if let Some(steps) = self.steps {
            steps.push(Step {
                rule: self.rule,
                matched,
                actual: actual(),
            });
        }
        matched
    }
}

#[track_caller]
pub(super) const fn node<R>(
    id: &'static str,
    yes: Target<R>,
    no: Target<R>,
    test: fn(&Passage, Recorder) -> bool,
) -> Node<R> {
    Node {
        id,
        yes,
        no,
        test,
        line: std::panic::Location::caller().line(),
    }
}
pub(super) const fn end<R>(role: R, rules: &'static [&'static str]) -> Target<R> {
    Target::End(Decision { role, rules })
}

pub(super) fn walk<R: Copy>(
    nodes: &[Node<R>],
    block: &Passage,
    mut steps: Option<&mut Vec<Step>>,
) -> Decision<R> {
    let mut next = nodes[0].id;
    for n in nodes {
        if n.id != next {
            continue;
        }
        let matched = (n.test)(
            block,
            Recorder {
                rule: n.id,
                steps: steps.as_deref_mut(),
            },
        );
        match if matched { n.yes } else { n.no } {
            Target::Next(id) => next = id,
            Target::End(d) => return d,
        }
    }
    unreachable!("missing forward node {next}")
}

pub(super) fn empty(b: &Passage, r: Recorder) -> bool {
    let t = b.text.trim();
    r.check(t.is_empty(), || json!({"length":t.chars().count()}))
}
pub(super) fn heading(b: &Passage, r: Recorder) -> bool {
    use PassageTag::*;
    r.check(
        b.toc_match || matches!(b.tag, H1 | H2 | H3 | H4 | H5 | H6),
        || json!({"tag":b.tag,"toc_match":b.toc_match}),
    )
}
pub(super) fn structure(b: &Passage) -> Value {
    json!({"tag":b.tag,"container":b.container,"code":b.code_content})
}

macro_rules! classifier {
    ($classifier:ident,$role:ident) => {
        pub struct $classifier;
        impl crate::Classifier for $classifier {
            type Input = crate::Passage;
            type Prediction = $role;
            fn classify(&self, input: &crate::Passage) -> $role {
                self.explain(input).role
            }
        }
        impl $classifier {
            pub fn explain(&self, b: &crate::Passage) -> super::passage::Decision<$role> {
                super::passage::walk(NODES, b, None)
            }
            pub fn trace(
                &self,
                b: &crate::Passage,
            ) -> (super::passage::Decision<$role>, Vec<super::passage::Step>) {
                let mut steps = Vec::new();
                let d = super::passage::walk(NODES, b, Some(&mut steps));
                (d, steps)
            }
        }
    };
}
pub(super) use classifier;
