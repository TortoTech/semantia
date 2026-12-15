use semantia::{
    Alignment, AttributionClassifier, AttributionRole as A, Classifier, Container, ContextBlock,
    ListClassifier, ListRole as L, Passage, PassageTag as Tag, QuoteClassifier, QuoteRole as Q,
    classifier::{
        attribution, list,
        passage::{Decision, Node, Step, Target},
        quote,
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
