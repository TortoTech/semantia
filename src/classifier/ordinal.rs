//! Standalone chapter numbers followed by an independently identified title.
use super::passage::{Node, Target::Next, classifier, empty, end, node, structure};
use crate::{Container, PassageTag as Tag};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeadingOrdinalRole {
    HeadingOrdinal,
    NotOrdinal,
}
use HeadingOrdinalRole::*;
classifier!(HeadingOrdinalClassifier, HeadingOrdinalRole);

fn heading(tag: Tag) -> bool {
    matches!(
        tag,
        Tag::H1 | Tag::H2 | Tag::H3 | Tag::H4 | Tag::H5 | Tag::H6
    )
}

fn roman(mut s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    // Consume one canonical digit at each magnitude. Reject forms such as MIXED or IIII.
    for (one, five, ten) in [('C', 'D', 'M'), ('X', 'L', 'C'), ('I', 'V', 'X')] {
        if let Some(rest) = s
            .strip_prefix(one)
            .and_then(|r| r.strip_prefix([five, ten]))
        {
            s = rest;
        } else {
            s = s.strip_prefix(five).unwrap_or(s);
            for _ in 0..3 {
                s = s.strip_prefix(one).unwrap_or(s);
            }
        }
    }
    s.is_empty()
}

fn ordinal(s: &str) -> bool {
    if s.chars().count() > 24 {
        return false;
    }
    let upper = s.to_ascii_uppercase();
    let label = upper.trim_matches(|c: char| c.is_whitespace() || ":—–".contains(c));
    if let Some(letter) = label
        .strip_prefix("APPENDIX")
        .or_else(|| label.strip_prefix("附录"))
    {
        let letter = letter.trim();
        return letter.len() == 1 && letter.as_bytes()[0].is_ascii_alphabetic();
    }
    let number = match label.split_once(char::is_whitespace) {
        Some(("CHAPTER" | "BOOK" | "PART" | "SECTION", n)) => n.trim(),
        _ => label,
    };
    let number = if let Some(rest) = number.strip_prefix('第') {
        let Some(n) = ["部分", "章", "卷", "篇", "节", "部", "册"]
            .iter()
            .find_map(|unit| rest.strip_suffix(unit))
        else {
            return false;
        };
        n.trim()
    } else {
        number
    };
    if number.is_empty() {
        return false;
    }
    roman(number)
        || (number.chars().count() <= 6
            && number
                .chars()
                .all(|c| "〇零一二三四五六七八九十百千万两".contains(c)))
        || (number.split('.').count() <= 4
            && number.split('.').all(|part| {
                (1..=3).contains(&part.len()) && part.bytes().all(|c| c.is_ascii_digit())
            }))
}

pub static NODES: &[Node<HeadingOrdinalRole>] = &[
    node(
        "empty",
        end(NotOrdinal, &["empty"]),
        Next("ordinal_excluded"),
        empty,
    ),
    node(
        "ordinal_excluded",
        end(NotOrdinal, &["ordinal_excluded"]),
        Next("invalid_ordinal"),
        |b, r| {
            r.check(
                b.container != Container::Body
                    || b.code_content
                    || b.evidence.page_marker
                    || b.evidence.embedded_content
                    || !(heading(b.tag) || matches!(b.tag, Tag::P | Tag::Div)),
                || {
                    let mut v = structure(b);
                    v["page_marker"] = json!(b.evidence.page_marker);
                    v["embedded_content"] = json!(b.evidence.embedded_content);
                    v
                },
            )
        },
    ),
    node(
        "invalid_ordinal",
        end(NotOrdinal, &["invalid_ordinal"]),
        Next("title_follows"),
        |b, r| {
            r.check(
                !ordinal(b.text.trim()),
                || json!({"prefix":b.text.chars().take(25).collect::<String>()}),
            )
        },
    ),
    node(
        "title_follows",
        end(HeadingOrdinal, &["title_follows"]),
        end(NotOrdinal, &["missing_title"]),
        |b, r| {
            let next = b.next.as_ref();
            let follows = next.is_some_and(|n| {
                let title = n.text.trim();
                (heading(n.tag) || (b.evidence.next_heading && matches!(n.tag, Tag::P | Tag::Div)))
                    && title.chars().any(char::is_alphabetic)
                    && !ordinal(title)
            });
            r.check(follows, || {
                json!({
                    "next":next.map(|n|n.tag),
                    "next_heading":b.evidence.next_heading,
                    "prefix":next.map(|n|n.text.chars().take(25).collect::<String>())
                })
            })
        },
    ),
];
