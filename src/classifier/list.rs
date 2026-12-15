//! Classify one item. Recover paragraph lists only from matching, consecutive siblings.
use super::passage::{Node, Target::Next, classifier, empty, end, heading, node, structure};
use crate::{Container, PassageTag as Tag};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ListRole {
    Ordered,
    Unordered,
    NotList,
}
use ListRole::*;
classifier!(ListClassifier, ListRole);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Family {
    Bullet,
    Number,
    Circled,
    Chinese,
    Letter,
    Roman,
}

#[derive(Clone, Copy)]
struct Marker<'a> {
    prefix: &'a str,
    family: Family,
    punctuation: char,
    ordinal: u32,
    letter: Option<u32>,
}
impl Marker<'_> {
    fn precedes(self, other: Marker) -> bool {
        if self.punctuation != other.punctuation {
            return false;
        }
        (self.family == other.family
            && (self.family == Family::Bullet || self.ordinal + 1 == other.ordinal))
            || self
                .letter
                .zip(other.letter)
                .is_some_and(|(a, b)| a + 1 == b)
    }
}
fn marker(text: &str) -> Option<Marker<'_>> {
    let t = text.trim_start();
    let first = t.chars().next()?;
    let tail = &t[first.len_utf8()..];
    let bullet = "•●◦▪▫‣⁃·◇◆♦◊○■□※»".contains(first);
    if bullet || ('①'..='⑳').contains(&first) {
        if !tail.chars().any(char::is_alphanumeric) {
            return None;
        }
        return Some(Marker {
            prefix: &t[..first.len_utf8()],
            family: if bullet {
                Family::Bullet
            } else {
                Family::Circled
            },
            punctuation: if bullet { first } else { '①' },
            ordinal: if bullet {
                0
            } else {
                first as u32 - '①' as u32 + 1
            },
            letter: None,
        });
    }
    let expected = match first {
        '(' => Some(')'),
        '（' => Some('）'),
        '[' => Some(']'),
        _ => None,
    };
    let value = if expected.is_some() { tail } else { t };
    let (i, close) = value
        .char_indices()
        .take(5)
        .find(|(_, c)| ".)、．）]".contains(*c))?;
    if expected.is_some_and(|c| c != close) || (close == ']' && expected.is_none()) {
        return None;
    }
    let body = &value[i + close.len_utf8()..];
    if body.trim_start().starts_with(char::is_numeric) || !body.chars().any(char::is_alphabetic) {
        return None;
    }
    let label = &value[..i];
    let letter = (label.len() == 1 && label.as_bytes()[0].is_ascii_alphabetic())
        .then(|| u32::from(label.as_bytes()[0].to_ascii_lowercase() - b'a') + 1);
    let (family, ordinal) = if label.len() <= 3 && label.bytes().all(|c| c.is_ascii_digit()) {
        let v = label.parse().ok()?;
        if !(1..=100).contains(&v) {
            return None;
        }
        (Family::Number, v)
    } else if let Some(i) = ["一", "二", "三", "四", "五", "六", "七", "八", "九", "十"]
        .iter()
        .position(|s| *s == label)
    {
        (Family::Chinese, i as u32 + 1)
    } else if let Some(i) = ["i", "ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x"]
        .iter()
        .position(|s| label.eq_ignore_ascii_case(s))
    {
        (Family::Roman, i as u32 + 1)
    } else {
        (Family::Letter, letter?)
    };
    Some(Marker {
        prefix: &t[..t.len() - body.len()],
        family,
        ordinal,
        letter,
        punctuation: if expected.is_some() { first } else { close },
    })
}

pub static NODES: &[Node<ListRole>] = &[
    node(
        "empty",
        end(NotList, &["empty"]),
        Next("heading_or_toc"),
        empty,
    ),
    node(
        "heading_or_toc",
        end(NotList, &["heading_or_toc"]),
        Next("native_ordered"),
        heading,
    ),
    node(
        "native_ordered",
        end(Ordered, &["native_ordered"]),
        Next("native_unordered"),
        |b, r| {
            r.check(b.tag == Tag::Li && b.container == Container::Ol, || {
                structure(b)
            })
        },
    ),
    node(
        "native_unordered",
        end(Unordered, &["native_unordered"]),
        Next("list_excluded"),
        |b, r| {
            r.check(b.tag == Tag::Li && b.container == Container::Ul, || {
                structure(b)
            })
        },
    ),
    node(
        "list_excluded",
        end(NotList, &["list_excluded"]),
        Next("no_marker"),
        |b, r| {
            r.check(
                b.tag != Tag::P || b.container != Container::Body || b.code_content,
                || structure(b),
            )
        },
    ),
    node(
        "no_marker",
        end(NotList, &["no_marker"]),
        Next("isolated_marker"),
        |b, r| {
            r.check(
                marker(&b.text).is_none(),
                || json!({"prefix":b.text.trim().chars().take(12).collect::<String>()}),
            )
        },
    ),
    node(
        "isolated_marker",
        end(NotList, &["isolated_marker"]),
        Next("bullet_marker"),
        |b, r| {
            let current = marker(&b.text).unwrap();
            let prev = b
                .previous
                .as_ref()
                .filter(|n| n.tag == Tag::P)
                .and_then(|n| marker(&n.text));
            let next = b
                .next
                .as_ref()
                .filter(|n| n.tag == Tag::P)
                .and_then(|n| marker(&n.text));
            let paired = prev.is_some_and(|m| m.precedes(current))
                || next.is_some_and(|m| current.precedes(m));
            r.check(!paired, || {
                json!({
                    "before": prev.map(|m|m.prefix), "marker": current.prefix,
                    "after": next.map(|m|m.prefix)
                })
            })
        },
    ),
    node(
        "bullet_marker",
        end(Unordered, &["paired_markers", "bullet_marker"]),
        end(Ordered, &["paired_markers", "ordinal_marker"]),
        |b, r| {
            let m = marker(&b.text).unwrap();
            r.check(m.family == Family::Bullet, || json!({"marker":m.prefix}))
        },
    ),
];
