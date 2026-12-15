//! Media sources and quotation credits. A signature needs a nearby quotation.
use super::passage::{Node, Target::Next, classifier, empty, end, heading, node, structure};
use crate::{Alignment, Container, Passage, PassageTag as Tag};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttributionRole {
    MediaSource,
    QuoteCredit,
    NotAttribution,
}
use AttributionRole::*;
classifier!(AttributionClassifier, AttributionRole);

pub(super) fn media_source(text: &str) -> bool {
    let text = text.trim();
    if let Some(rest) = text.strip_prefix('©') {
        return !rest.trim().is_empty();
    }
    let Some((prefix, value)) = text.split_once([':', '：']) else {
        return false;
    };
    !value.trim().is_empty()
        && matches!(
            prefix.trim().to_ascii_lowercase().as_str(),
            "source"
                | "sources"
                | "credit"
                | "credits"
                | "photo credit"
                | "来源"
                | "來源"
                | "图片来源"
                | "圖片來源"
                | "资料来源"
                | "資料來源"
                | "数据来源"
                | "數據來源"
                | "图源"
                | "圖源"
                | "版权"
                | "版權"
        )
}

pub(super) fn signature(tag: Tag, text: &str, alignment: Alignment) -> bool {
    let t = text.trim();
    if t.is_empty()
        || t.chars().count() > 120
        || t.split_whitespace().count() > 18
        || !t.chars().any(char::is_alphabetic)
        || t.contains(['?', '!', '？', '！'])
        || media_source(t)
    {
        return false;
    }
    // Dialogue may start with the same dash as a signature.
    if alignment != Alignment::Right
        && tag != Tag::Cite
        && t.ends_with(['.', '。', '”', '」', '』'])
    {
        return false;
    }
    tag == Tag::Cite
        || (matches!(tag, Tag::P | Tag::Blockquote)
            && (t.starts_with(['—', '–'])
                || (alignment == Alignment::Right && !t.ends_with(['.', '。', '”', '」', '』']))))
}

pub(super) fn signature_evidence(b: &Passage) -> serde_json::Value {
    json!({
        "prefix": b.text.trim().chars().take(16).collect::<String>(),
        "alignment": b.alignment, "length": b.text.trim().chars().count(),
        "words": b.text.split_whitespace().count()
    })
}

pub(super) const MIN_INSET: f32 = 4.0;
pub(super) fn quote_context(b: &Passage) -> bool {
    b.container == Container::Blockquote
        || b.previous.as_ref().is_some_and(|p| {
            p.tag == Tag::Blockquote
                || (p.tag == Tag::P
                    && p.inset_px >= MIN_INSET
                    && b.alignment == Alignment::Right
                    && b.inset_px <= p.inset_px + 0.5)
        })
        || b.next
            .as_ref()
            .is_some_and(|p| p.tag == Tag::Blockquote && b.tag == Tag::Cite)
}

pub static NODES: &[Node<AttributionRole>] = &[
    node(
        "empty",
        end(NotAttribution, &["empty"]),
        Next("heading_or_toc"),
        empty,
    ),
    node(
        "heading_or_toc",
        end(NotAttribution, &["heading_or_toc"]),
        Next("credit_excluded"),
        heading,
    ),
    node(
        "credit_excluded",
        end(NotAttribution, &["credit_excluded"]),
        Next("source_prefix"),
        |b, r| {
            r.check(
                !matches!(b.tag, Tag::P | Tag::Cite | Tag::Blockquote)
                    || b.code_content
                    || !matches!(
                        b.container,
                        Container::Body
                            | Container::Figure
                            | Container::Table
                            | Container::Blockquote
                    ),
                || structure(b),
            )
        },
    ),
    node(
        "source_prefix",
        Next("media_context"),
        Next("weak_signature"),
        |b, r| {
            r.check(
                media_source(&b.text),
                || json!({"prefix":b.text.chars().take(20).collect::<String>()}),
            )
        },
    ),
    node(
        "weak_signature",
        end(NotAttribution, &["no_signature"]),
        Next("quote_context"),
        |b, r| {
            r.check(!signature(b.tag, &b.text, b.alignment), || {
                signature_evidence(b)
            })
        },
    ),
    node(
        "quote_context",
        end(QuoteCredit, &["signature", "quote_context"]),
        end(NotAttribution, &["no_quote_context"]),
        |b, r| {
            r.check(quote_context(b), || {
                json!({
                    "container": b.container, "previous": b.previous.as_ref().map(|p|p.tag),
                    "inset": b.previous.as_ref().map(|p|p.inset_px),
                    "next": b.next.as_ref().map(|p|p.tag)
                })
            })
        },
    ),
    node(
        "media_context",
        end(MediaSource, &["source_prefix", "media_context"]),
        end(NotAttribution, &["no_media_context"]),
        |b, r| {
            let near = [&b.previous, &b.next].into_iter().flatten().any(|p| {
                matches!(
                    p.tag,
                    Tag::Img | Tag::Table | Tag::Figcaption | Tag::Caption
                )
            });
            r.check(
                near || matches!(b.container, Container::Figure | Container::Table),
                || {
                    json!({
                        "container": b.container, "previous": b.previous.as_ref().map(|p|p.tag),
                        "next": b.next.as_ref().map(|p|p.tag)
                    })
                },
            )
        },
    ),
];
