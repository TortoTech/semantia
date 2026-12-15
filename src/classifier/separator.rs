//! Structural breaks, decorative symbols, thin ornaments and authored blank space.
use super::passage::{Node, Target::Next, classifier, end, node, structure};
use crate::{Alignment, Container, Passage, PassageTag as Tag};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeparatorRole {
    Rule,
    Symbols,
    Ornament,
    Spacing,
    NotSeparator,
}
use SeparatorRole::*;
classifier!(SeparatorClassifier, SeparatorRole);

fn compact(b: &Passage) -> String {
    b.text
        .chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '\u{200b}' | '\u{2060}' | '\u{feff}'))
        .take(33)
        .collect()
}

fn symbols(b: &Passage, s: &str) -> bool {
    let n = s.chars().count();
    if !(1..=32).contains(&n) {
        return false;
    }
    let first = s.chars().next().unwrap();
    if n >= 3 && "*＊※•⁂⁎✻✽".contains(first) && s.chars().all(|c| c == first) {
        return true;
    }
    if b.evidence.aria_hidden && !s.chars().any(char::is_alphanumeric) {
        return true;
    }
    let weak = matches!(s, "▲" | "◆" | "❦" | "❧")
        || (n >= 3 && s.chars().all(|c| "-—–─━_".contains(c)))
        || (n >= 4
            && s.strip_suffix('▲')
                .is_some_and(|line| line.chars().all(|c| "-—─".contains(c))));
    let neighbors = [b.previous.as_ref(), b.next.as_ref()];
    weak && b.alignment == Alignment::Center
        && (neighbors
            .iter()
            .any(|n| n.is_some_and(|p| p.tag == Tag::Hr))
            || (b.evidence.authored_spacing
                && neighbors
                    .iter()
                    .all(|n| n.is_some_and(|p| p.tag == Tag::P && p.text.chars().count() >= 40))))
}

pub static NODES: &[Node<SeparatorRole>] = &[
    node(
        "separator_excluded",
        end(NotSeparator, &["separator_excluded"]),
        Next("horizontal_rule"),
        |b, r| {
            r.check(
                b.container != Container::Body
                    || b.code_content
                    || b.toc_match
                    || b.evidence.embedded_content
                    || !matches!(b.tag, Tag::Hr | Tag::P | Tag::Div | Tag::Img),
                || {
                    let mut v = structure(b);
                    v["embedded_content"] = json!(b.evidence.embedded_content);
                    v["toc_match"] = json!(b.toc_match);
                    v
                },
            )
        },
    ),
    node(
        "horizontal_rule",
        end(Rule, &["horizontal_rule"]),
        Next("thin_ornament"),
        |b, r| {
            let border = b.tag != Tag::Img
                && b.evidence.aria_hidden
                && b.evidence.visible_border
                && compact(b).is_empty();
            r.check(b.tag == Tag::Hr || border, || {
                json!({
                    "tag":b.tag,"container":b.container,
                    "aria_hidden":b.evidence.aria_hidden,"visible_border":b.evidence.visible_border
                })
            })
        },
    ),
    node(
        "thin_ornament",
        end(Ornament, &["thin_ornament"]),
        Next("ordinary_image"),
        |b, r| {
            let caption = b
                .previous
                .iter()
                .chain(&b.next)
                .any(|n| matches!(n.tag, Tag::Caption | Tag::Figcaption));
            let thin = b.evidence.image_px.is_some_and(|[w, h]| {
                (32..=512).contains(&w) && (1..=8).contains(&h) && w >= 8 * h
            });
            r.check(
                b.tag == Tag::Img && !caption && b.text.trim().is_empty() && thin,
                || {
                    json!({
                        "image_px":b.evidence.image_px,"caption":caption,
                        "prefix":b.text.chars().take(20).collect::<String>()
                    })
                },
            )
        },
    ),
    node(
        "ordinary_image",
        end(NotSeparator, &["ordinary_image"]),
        Next("blank_space"),
        |b, r| r.check(b.tag == Tag::Img, || structure(b)),
    ),
    node(
        "blank_space",
        end(Spacing, &["blank_space"]),
        Next("separator_symbols"),
        |b, r| {
            let spacing = b.evidence.authored_spacing || b.text.contains(['\u{a0}', '\u{3000}']);
            r.check(spacing && compact(b).is_empty(), || {
                json!({
                    "authored_spacing":b.evidence.authored_spacing,
                    "length":b.text.chars().count()
                })
            })
        },
    ),
    node(
        "separator_symbols",
        end(Symbols, &["separator_symbols"]),
        end(NotSeparator, &["no_separator"]),
        |b, r| {
            let s = compact(b);
            r.check(symbols(b,&s),||json!({
                "prefix":s,"alignment":b.alignment,
                "aria_hidden":b.evidence.aria_hidden,"authored_spacing":b.evidence.authored_spacing,
                "previous":b.previous.as_ref().map(|n|n.tag),"next":b.next.as_ref().map(|n|n.tag)
            }))
        },
    ),
];
