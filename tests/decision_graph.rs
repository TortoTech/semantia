use semantia::{
    Alignment, Block, Classifier, HeadingClassifier, Role, Tag,
    classifier::heading::{ENTRY, NODES, Rule, Target},
    eval::Case,
};
use std::collections::BTreeSet;

#[test]
fn graph_is_reachable_and_every_branch_moves_forward() {
    let mut reached = BTreeSet::from([ENTRY as usize]);
    for (i, node) in NODES.iter().enumerate() {
        assert_eq!(node.id as usize, i);
        assert!(reached.contains(&i));
        for target in [node.yes, node.no] {
            if let Target::Next(next) = target {
                assert!((i + 1..NODES.len()).contains(&(next as usize)));
                reached.insert(next as usize);
            }
        }
    }
}

fn verify(input: &Block, visited: &mut BTreeSet<(usize, bool)>) {
    let (decision, steps) = HeadingClassifier.trace(input);
    assert_eq!(decision, HeadingClassifier.explain(input));
    assert_eq!(decision.role, HeadingClassifier.classify(input));
    let mut target = Target::Next(ENTRY);
    for step in steps {
        let Target::Next(rule) = target else {
            panic!("continued past a result")
        };
        assert_eq!(step.rule, rule);
        visited.insert((rule as usize, step.matched));
        let node = &NODES[rule as usize];
        target = if step.matched { node.yes } else { node.no };
    }
    let Target::End(result) = target else {
        panic!("missing result")
    };
    assert_eq!(result, decision);
}

#[test]
fn replay_both_branches_of_every_node() {
    let cases: Vec<Case<Block, Role>> =
        serde_json::from_str(include_str!("../fixtures/headings.json")).unwrap();
    let mut visited = BTreeSet::new();
    for case in &cases {
        verify(&case.input, &mut visited);
    }
    // Exercise rare paths without inflating coverage of the published examples.
    let mut input = Block {
        tag: Tag::P,
        text: String::new(),
        bold_ratio: 1.0,
        font_size_ratio: 1.0,
        alignment: Alignment::Center,
        toc_match: false,
        next_is_prose: false,
    };
    for text in [String::new(), "水".repeat(49), "123".into(), "Title".into()] {
        input.text = text;
        verify(&input, &mut visited);
    }
    input.next_is_prose = true;
    verify(&input, &mut visited);
    input.alignment = Alignment::Left;
    verify(&input, &mut visited);
    assert_eq!(visited.len(), 2 * NODES.len());
}

#[test]
fn caption_returns_before_the_style_checks() {
    let input = Block {
        tag: Tag::P,
        text: "Figure 3  Tides".into(),
        bold_ratio: 1.0,
        font_size_ratio: 1.3,
        alignment: Alignment::Center,
        toc_match: false,
        next_is_prose: true,
    };
    let (decision, steps) = HeadingClassifier.trace(&input);
    assert_eq!(decision.role, Role::Paragraph);
    assert_eq!(
        steps
            .iter()
            .map(|s| (s.rule, s.matched))
            .collect::<Vec<_>>(),
        [
            (Rule::Empty, false),
            (Rule::NativeHeading, false),
            (Rule::TocMatch, false),
            (Rule::CaptionOrCredit, true)
        ]
    );
}
