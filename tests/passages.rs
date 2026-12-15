use semantia::{
    Alignment, AttributionClassifier, AttributionRole as A, Classifier, Container, ContextBlock,
    DefinitionClassifier, DefinitionRole as D, FootnoteClassifier, FootnoteRole as F,
    HeadingOrdinalClassifier, HeadingOrdinalRole as O, ListClassifier, ListRole as L, NoteRole,
    Passage, PassageTag as Tag, QuoteClassifier, QuoteRole as Q, SeparatorClassifier,
    SeparatorRole as S,
    classifier::{
        attribution, definition, footnote, list, ordinal,
        passage::{Decision, Node, Step, Target},
        quote, separator,
    },
    eval::{Case, validate},
};
use serde::de::DeserializeOwned;
use std::{collections::BTreeSet, fmt::Debug};

fn body(t: &str) -> Passage {
    serde_json::from_value(serde_json::json!({"tag":"p","text":t})).unwrap()
}
fn sibling(t: &str) -> ContextBlock {
    ContextBlock {
        tag: Tag::P,
        text: t.into(),
        alignment: Alignment::Left,
        inset_px: 0.0,
    }
}

fn verify<R: Copy + Debug + Eq + DeserializeOwned>(
    examples: &str,
    nodes: &[Node<R>],
    trace: impl Fn(&Passage) -> (Decision<R>, Vec<Step>),
    classify: impl Fn(&Passage) -> R,
    explain: impl Fn(&Passage) -> Decision<R>,
) {
    let cases: Vec<Case<Passage, R>> = serde_json::from_str(examples).unwrap();
    validate(&cases).unwrap();
    assert_eq!(cases.len(), 8);
    let mut seen = BTreeSet::new();
    let mut branches = BTreeSet::new();
    for (i, n) in nodes.iter().enumerate() {
        assert!(seen.insert(n.id));
        for target in [n.yes, n.no] {
            if let Target::Next(id) = target {
                assert!(nodes[i + 1..].iter().any(|n| n.id == id));
            }
        }
    }
    let mut verify_case = |input: &Passage| {
        let (decision, steps) = trace(input);
        assert_eq!(decision, explain(input));
        assert_eq!(decision.role, classify(input));
        let mut target = Target::Next(nodes[0].id);
        for step in steps {
            let Target::Next(id) = target else {
                panic!("step after exit")
            };
            assert_eq!(step.rule, id);
            assert!(step.actual.is_object());
            branches.insert((id, step.matched));
            let n = nodes.iter().find(|n| n.id == id).unwrap();
            target = if step.matched { n.yes } else { n.no };
        }
        let Target::End(end) = target else {
            panic!("missing result")
        };
        assert_eq!(decision, end);
        decision.role
    };
    for case in cases {
        assert_eq!(verify_case(&case.input), case.expected, "{}", case.id);
    }
    verify_case(&body(" "));
    verify_case(&body("— Mira Bell"));
    let mut b = body("1. Introduction");
    b.toc_match = true;
    verify_case(&b);
    b.toc_match = false;
    b.container = Container::References;
    verify_case(&b);
    assert_eq!(branches.len(), nodes.len() * 2);
}

#[test]
fn public_predictions_match_and_all_graph_branches_replay() {
    verify(
        include_str!("../fixtures/attributions.json"),
        attribution::NODES,
        |b| AttributionClassifier.trace(b),
        |b| AttributionClassifier.classify(b),
        |b| AttributionClassifier.explain(b),
    );
    verify(
        include_str!("../fixtures/lists.json"),
        list::NODES,
        |b| ListClassifier.trace(b),
        |b| ListClassifier.classify(b),
        |b| ListClassifier.explain(b),
    );
    verify(
        include_str!("../fixtures/quotes.json"),
        quote::NODES,
        |b| QuoteClassifier.trace(b),
        |b| QuoteClassifier.classify(b),
        |b| QuoteClassifier.explain(b),
    );
    verify(
        include_str!("../fixtures/footnotes.json"),
        footnote::NODES,
        |b| FootnoteClassifier.trace(b),
        |b| FootnoteClassifier.classify(b),
        |b| FootnoteClassifier.explain(b),
    );
    verify(
        include_str!("../fixtures/definitions.json"),
        definition::NODES,
        |b| DefinitionClassifier.trace(b),
        |b| DefinitionClassifier.classify(b),
        |b| DefinitionClassifier.explain(b),
    );
    verify(
        include_str!("../fixtures/separators.json"),
        separator::NODES,
        |b| SeparatorClassifier.trace(b),
        |b| SeparatorClassifier.classify(b),
        |b| SeparatorClassifier.explain(b),
    );
    verify(
        include_str!("../fixtures/ordinals.json"),
        ordinal::NODES,
        |b| HeadingOrdinalClassifier.trace(b),
        |b| HeadingOrdinalClassifier.classify(b),
        |b| HeadingOrdinalClassifier.explain(b),
    );
}

#[test]
fn paragraph_lists_require_a_matching_neighbor_in_reading_order() {
    for (one, two, expected) in [
        ("①进港", "②出港", L::Ordered),
        ("（一）进港", "（二）出港", L::Ordered),
        ("(i) Bay", "(ii) Cape", L::Ordered),
        ("h) Bay", "i) Cape", L::Ordered),
        ("A. North", "B. South", L::Ordered),
        ("▪ Bay", "▪ Cape", L::Unordered),
        ("1. North", "3. South", L::NotList),
        ("2. North", "1. South", L::NotList),
        ("1. North", "2) South", L::NotList),
        ("1.1 North", "2.1 South", L::NotList),
        ("• Bay", "▪ Cape", L::NotList),
        ("— Bay", "— Cape", L::NotList),
        ("2024. North", "2025. South", L::NotList),
    ] {
        let mut b = body(one);
        b.next = Some(sibling(two));
        assert_eq!(ListClassifier.classify(&b), expected, "{one}");
        let mut b2 = body(two);
        b2.previous = Some(sibling(one));
        assert_eq!(ListClassifier.classify(&b2), expected, "{two}");
        b.next.as_mut().unwrap().tag = Tag::H3;
        assert_eq!(ListClassifier.classify(&b), L::NotList);
    }
    for container in [
        Container::Nav,
        Container::References,
        Container::Notes,
        Container::Table,
        Container::Figure,
        Container::Pre,
        Container::Blockquote,
    ] {
        let mut b = body("1. Bay");
        b.next = Some(sibling("2. Cape"));
        b.container = container;
        assert_eq!(ListClassifier.classify(&b), L::NotList);
    }
}

#[test]
fn source_needs_media_and_credit_needs_a_quote() {
    let mut b = body("資料來源：海洋研究室");
    assert_eq!(AttributionClassifier.classify(&b), A::NotAttribution);
    b.container = Container::Figure;
    assert_eq!(AttributionClassifier.classify(&b), A::MediaSource);
    for t in ["Source: ", "注：来自海洋研究室", "Source of the tide"] {
        b.text = t.into();
        assert_eq!(AttributionClassifier.classify(&b), A::NotAttribution);
    }
    let mut cite = body("Tide notes");
    cite.tag = Tag::Cite;
    assert_eq!(AttributionClassifier.classify(&cite), A::NotAttribution);
    cite.next = Some(ContextBlock {
        tag: Tag::Blockquote,
        ..sibling("The water rose.")
    });
    assert_eq!(AttributionClassifier.classify(&cite), A::QuoteCredit);
    let mut dialogue = body("— Are you sure?");
    dialogue.container = Container::Blockquote;
    assert_eq!(AttributionClassifier.classify(&dialogue), A::NotAttribution);
    assert_eq!(QuoteClassifier.classify(&dialogue), Q::Quote);
    dialogue.text = "— I brought a map.".into();
    assert_eq!(AttributionClassifier.classify(&dialogue), A::NotAttribution);
    assert_eq!(QuoteClassifier.classify(&dialogue), Q::Quote);
}

#[test]
fn inset_is_not_sufficient_and_preformatted_content_stays_open() {
    let mut b = body("The harbor is quiet.");
    b.inset_px = 4.0;
    b.next = Some(sibling("— Mira"));
    assert_eq!(QuoteClassifier.classify(&b), Q::NotQuote);
    b.next.as_mut().unwrap().alignment = Alignment::Right;
    assert_eq!(QuoteClassifier.classify(&b), Q::Quote);
    b.inset_px = 3.9;
    assert_eq!(QuoteClassifier.classify(&b), Q::NotQuote);
    b.tag = Tag::Blockquote;
    b.code_content = true;
    assert_eq!(QuoteClassifier.classify(&b), Q::Undecided);
    b.toc_match = true;
    assert_eq!(QuoteClassifier.classify(&b), Q::NotQuote);
}

#[test]
fn cli_loads_only_requested_task() {
    for task in ["lists", "quotes", "attributions"] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_semantia"))
            .args(["eval", "--task", task, "--examples"])
            .output()
            .unwrap();
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(
            output.status.success()
                && text.contains("Passed 8/8")
                && text.contains(&format!("{task} evaluation"))
        );
    }
}

#[test]
fn an_ordinal_needs_a_separate_non_numeric_title() {
    let mut b = body("1");
    let mut title = sibling("The lost coast");
    title.tag = Tag::H2;
    b.next = Some(title);
    for number in [
        "Chapter 1",
        "Part VIII",
        "2.3",
        "附录 A",
        "Appendix C",
        "第十二章",
        "第 2 卷",
        "四",
    ] {
        b.text = number.into();
        assert_eq!(
            HeadingOrdinalClassifier.classify(&b),
            O::HeadingOrdinal,
            "{number}"
        );
    }
    for other in [
        "A",
        "IIII",
        "1..1",
        "2011",
        "0.9206",
        "Chapter 1: Winds",
        "第七章 海风",
        "Appendix",
    ] {
        b.text = other.into();
        assert_eq!(
            HeadingOrdinalClassifier.classify(&b),
            O::NotOrdinal,
            "{other}"
        );
    }
    b.text = "Chapter 1".into();
    for other in ["", "81", "Part II", "—"] {
        b.next.as_mut().unwrap().text = other.into();
        assert_eq!(HeadingOrdinalClassifier.classify(&b), O::NotOrdinal);
    }
    b.next = None;
    b.evidence.next_heading = true;
    assert_eq!(HeadingOrdinalClassifier.classify(&b), O::NotOrdinal);
}

#[test]
fn separator_marks_and_whitespace_need_context() {
    let mut b = body("◆");
    b.alignment = Alignment::Center;
    b.previous = Some(sibling(&"a".repeat(40)));
    b.next = b.previous.clone();
    assert_eq!(SeparatorClassifier.classify(&b), S::NotSeparator);
    b.evidence.authored_spacing = true;
    assert_eq!(SeparatorClassifier.classify(&b), S::Symbols);
    b.next = None;
    assert_eq!(SeparatorClassifier.classify(&b), S::NotSeparator);
    for t in ["\u{a0}", "\u{3000}"] {
        assert_eq!(SeparatorClassifier.classify(&body(t)), S::Spacing);
    }
    assert_eq!(SeparatorClassifier.classify(&body(" \t")), S::NotSeparator);
    assert_eq!(
        SeparatorClassifier.classify(&body("*\u{200b}* *")),
        S::Symbols
    );
    assert_eq!(
        SeparatorClassifier.classify(&body(&"*".repeat(33))),
        S::NotSeparator
    );
    let mut hidden = body("");
    hidden.evidence.aria_hidden = true;
    hidden.evidence.visible_border = true;
    assert_eq!(SeparatorClassifier.classify(&hidden), S::Rule);
    hidden.evidence.embedded_content = true;
    assert_eq!(SeparatorClassifier.classify(&hidden), S::NotSeparator);
}

#[test]
fn only_thin_unlabeled_images_qualify_as_ornaments() {
    let mut b = body("");
    b.tag = Tag::Img;
    for (dimensions, role) in [
        ([32, 4], S::Ornament),
        ([512, 8], S::Ornament),
        ([513, 1], S::NotSeparator),
        ([32, 5], S::NotSeparator),
        ([128, 0], S::NotSeparator),
        ([200, 9], S::NotSeparator),
    ] {
        b.evidence.image_px = Some(dimensions);
        assert_eq!(SeparatorClassifier.classify(&b), role);
    }
    b.evidence.image_px = Some([128, 4]);
    b.text = "Wind direction".into();
    assert_eq!(SeparatorClassifier.classify(&b), S::NotSeparator);
}

#[test]
fn definitions_require_their_own_structure() {
    let mut b = body("Term");
    b.tag = Tag::Dt;
    assert_eq!(DefinitionClassifier.classify(&b), D::NotDefinition);
    b.tag = Tag::P;
    b.container = Container::Glossary;
    for text in ["12:30", " : body", "term:  ", "https://example.org"] {
        b.text = text.into();
        assert_eq!(DefinitionClassifier.classify(&b), D::NotDefinition);
    }
    b.text = format!("{}：潮", "风".repeat(79));
    assert_eq!(DefinitionClassifier.classify(&b), D::GlossaryEntry);
    b.text.insert(0, '海');
    assert_eq!(DefinitionClassifier.classify(&b), D::NotDefinition);
    b.text = "Title: Subtitle".into();
    b.evidence.embedded_content = true;
    assert_eq!(DefinitionClassifier.classify(&b), D::NotDefinition);
}

#[test]
fn implicit_notes_require_both_links_and_a_supported_context() {
    let mut b = body("1. At the pier.");
    b.container = Container::Notes;
    for target in [true, false] {
        for backlink in [true, false] {
            b.evidence.note_target = target;
            b.evidence.backlink = backlink;
            assert_eq!(
                FootnoteClassifier.classify(&b),
                if target && backlink {
                    F::Footnote
                } else {
                    F::NotFootnote
                }
            );
        }
    }
    b.evidence.note_role = Some(NoteRole::Footnote);
    b.container = Container::Nav;
    assert_eq!(FootnoteClassifier.classify(&b), F::NotFootnote);
    b.container = Container::Body;
    b.tag = Tag::Section;
    b.evidence.note_role = Some(NoteRole::Footnotes);
    assert_eq!(FootnoteClassifier.classify(&b), F::NoteSection);
}
