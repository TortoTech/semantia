//! Native definition pairs and compact entries in a known glossary.
use super::passage::{Node, Target::Next, classifier, empty, end, heading, node, structure};
use crate::{Container, PassageTag as Tag};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DefinitionRole {
    Term,
    Description,
    GlossaryEntry,
    NotDefinition,
}
use DefinitionRole::*;
classifier!(DefinitionClassifier, DefinitionRole);

pub static NODES: &[Node<DefinitionRole>] = &[
    node(
        "empty",
        end(NotDefinition, &["empty"]),
        Next("heading_or_toc"),
        empty,
    ),
    node(
        "heading_or_toc",
        end(NotDefinition, &["heading_or_toc"]),
        Next("native_term"),
        heading,
    ),
    node(
        "native_term",
        end(Term, &["native_term"]),
        Next("native_description"),
        |b, r| {
            r.check(b.tag == Tag::Dt && b.container == Container::Dl, || {
                structure(b)
            })
        },
    ),
    node(
        "native_description",
        end(Description, &["native_description"]),
        Next("outside_glossary"),
        |b, r| {
            r.check(b.tag == Tag::Dd && b.container == Container::Dl, || {
                structure(b)
            })
        },
    ),
    node(
        "outside_glossary",
        end(NotDefinition, &["outside_glossary"]),
        Next("glossary_pair"),
        |b, r| {
            r.check(
                b.container != Container::Glossary
                    || b.tag != Tag::P
                    || b.code_content
                    || b.evidence.embedded_content,
                || {
                    let mut v = structure(b);
                    v["embedded_content"] = json!(b.evidence.embedded_content);
                    v
                },
            )
        },
    ),
    node(
        "glossary_pair",
        end(GlossaryEntry, &["glossary_pair"]),
        end(NotDefinition, &["missing_pair"]),
        |b, r| {
            let pair = b.text.trim().split_once([':', '：']);
            r.check(
                pair.is_some_and(|(term, def)| {
                    term.chars().count() < 80
                        && term.chars().any(char::is_alphabetic)
                        && !def.trim().is_empty()
                        && !def.trim_start().starts_with("//")
                }),
                || json!({"prefix":b.text.chars().take(36).collect::<String>()}),
            )
        },
    ),
];
