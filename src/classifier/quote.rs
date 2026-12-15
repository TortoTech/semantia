//! Authored quotes and conservative recovery of indented, attributed prose.
use super::{
    attribution::{MIN_INSET, media_source, quote_context, signature, signature_evidence},
    passage::{Node, Target::Next, classifier, empty, end, heading, node, structure},
};
use crate::{Alignment, Container, PassageTag as Tag};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuoteRole {
    Quote,
    NotQuote,
    Undecided,
}
use QuoteRole::*;
classifier!(QuoteClassifier, QuoteRole);

pub static NODES: &[Node<QuoteRole>] = &[
    node(
        "empty",
        end(NotQuote, &["empty"]),
        Next("heading_or_toc"),
        empty,
    ),
    node(
        "heading_or_toc",
        end(NotQuote, &["heading_or_toc"]),
        Next("ambiguous_code"),
        heading,
    ),
    node(
        "ambiguous_code",
        end(Undecided, &["ambiguous_code"]),
        Next("quote_excluded"),
        |b, r| {
            r.check(
                b.code_content
                    || matches!(b.tag, Tag::Pre | Tag::Code)
                    || b.container == Container::Pre,
                || structure(b),
            )
        },
    ),
    node(
        "quote_excluded",
        end(NotQuote, &["quote_excluded"]),
        Next("is_signature"),
        |b, r| {
            r.check(
                !matches!(b.tag, Tag::P | Tag::Blockquote)
                    || !matches!(b.container, Container::Body | Container::Blockquote),
                || structure(b),
            )
        },
    ),
    node(
        "is_signature",
        end(NotQuote, &["is_signature"]),
        Next("native_quote"),
        |b, r| {
            let credit = quote_context(b) && signature(b.tag, &b.text, b.alignment);
            r.check(media_source(&b.text) || credit, || signature_evidence(b))
        },
    ),
    node(
        "native_quote",
        end(Quote, &["native_quote"]),
        Next("weak_indent"),
        |b, r| {
            r.check(
                b.tag == Tag::Blockquote || b.container == Container::Blockquote,
                || structure(b),
            )
        },
    ),
    node(
        "weak_indent",
        end(NotQuote, &["weak_indent"]),
        Next("following_credit"),
        |b, r| {
            r.check(
                b.inset_px < MIN_INSET || b.alignment == Alignment::Right,
                || json!({"inset":b.inset_px,"alignment":b.alignment,"min":MIN_INSET}),
            )
        },
    ),
    node(
        "following_credit",
        end(Quote, &["indented_body", "following_credit"]),
        end(NotQuote, &["no_following_credit"]),
        |b, r| {
            let next = b.next.as_ref();
            let credit = next.is_some_and(|p| {
                matches!(p.tag, Tag::P | Tag::Cite)
                    && p.alignment == Alignment::Right
                    && p.inset_px <= b.inset_px + 0.5
                    && signature(p.tag, &p.text, p.alignment)
            });
            r.check(credit, || {
                json!({
                    "alignment": next.map(|p|p.alignment), "inset": next.map(|p|p.inset_px),
                    "prefix": next.map(|p|p.text.chars().take(16).collect::<String>())
                })
            })
        },
    ),
];
