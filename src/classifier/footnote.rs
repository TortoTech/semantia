//! Note bodies and collections. Inline references are outside this task.
use super::passage::{Node, Target::Next, classifier, empty, end, heading, node, structure};
use crate::{Container, NoteRole, PassageTag as Tag};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FootnoteRole {
    Footnote,
    Endnote,
    NoteSection,
    NotFootnote,
}
use FootnoteRole::*;
classifier!(FootnoteClassifier, FootnoteRole);

pub static NODES: &[Node<FootnoteRole>] = &[
    node(
        "empty",
        end(NotFootnote, &["empty"]),
        Next("note_section"),
        empty,
    ),
    node(
        "note_section",
        end(NoteSection, &["note_section"]),
        Next("heading_or_toc"),
        |b, r| {
            r.check(
                matches!(
                    b.evidence.note_role,
                    Some(NoteRole::Footnotes | NoteRole::Endnotes)
                ),
                || json!({"note_role":b.evidence.note_role}),
            )
        },
    ),
    node(
        "heading_or_toc",
        end(NotFootnote, &["heading_or_toc"]),
        Next("note_excluded"),
        heading,
    ),
    node(
        "note_excluded",
        end(NotFootnote, &["note_excluded"]),
        Next("explicit_footnote"),
        |b, r| {
            r.check(
                b.code_content
                    || !matches!(
                        b.tag,
                        Tag::P | Tag::Aside | Tag::Div | Tag::Section | Tag::Li
                    )
                    || !matches!(
                        b.container,
                        Container::Body | Container::Notes | Container::Ol | Container::Ul
                    ),
                || structure(b),
            )
        },
    ),
    node(
        "explicit_footnote",
        end(Footnote, &["explicit_footnote"]),
        Next("explicit_endnote"),
        |b, r| {
            r.check(
                b.evidence.note_role == Some(NoteRole::Footnote),
                || json!({"note_role":b.evidence.note_role}),
            )
        },
    ),
    node(
        "explicit_endnote",
        end(Endnote, &["explicit_endnote"]),
        Next("linked_note"),
        |b, r| {
            r.check(
                b.evidence.note_role == Some(NoteRole::Endnote),
                || json!({"note_role":b.evidence.note_role}),
            )
        },
    ),
    node(
        "linked_note",
        end(Footnote, &["linked_note"]),
        end(NotFootnote, &["unverified_note"]),
        |b, r| {
            r.check(
                b.evidence.note_target && b.evidence.backlink,
                || json!({"note_target":b.evidence.note_target,"backlink":b.evidence.backlink}),
            )
        },
    ),
];
