use semantia::{
    Alignment, CaptionClassifier, CaptionInput,
    CaptionRole::{self, *},
    CaptionTag, Classifier, Neighbor,
    NeighborTag::{self, *},
    classifier::caption::{ENTRY, NODES, Target},
    eval::{self, Case},
};
use std::collections::BTreeSet;

fn paragraph(text: &str, next: NeighborTag) -> CaptionInput {
    CaptionInput {
        tag: CaptionTag::P,
        text: text.into(),
        bold_ratio: 0.,
        font_size_ratio: 1.,
        alignment: Alignment::Left,
        toc_match: false,
        previous: None,
        next: Some(Neighbor { tag: next }),
        shared_figure: false,
    }
}

#[test]
fn replay_every_branch_and_check_public_predictions() {
    let cases: Vec<Case<CaptionInput, CaptionRole>> =
        serde_json::from_str(include_str!("../fixtures/captions.json")).unwrap();
    eval::validate(&cases).unwrap();
    assert_eq!(cases.len(), 12);
    let mut visited = BTreeSet::new();
    let mut verify = |input: &CaptionInput, expected| {
        let (d, trace) = CaptionClassifier.trace(input);
        assert_eq!(d.role, expected, "{}", input.text);
        assert_eq!(d, CaptionClassifier.explain(input));
        assert_eq!(d.role, CaptionClassifier.classify(input));
        let mut target = Target::Next(ENTRY);
        for step in trace {
            let Target::Next(rule) = target else {
                panic!("unexpected step")
            };
            let node = &NODES[rule as usize];
            assert_eq!(node.id, rule);
            assert_eq!(step.rule, rule);
            assert!(step.actual.is_object());
            visited.insert((rule as usize, step.matched));
            target = if step.matched { node.yes } else { node.no };
            if let Target::Next(next) = target {
                assert!((next as usize) > (rule as usize));
            }
        }
        let Target::End(result) = target else {
            panic!("missing result")
        };
        assert_eq!(result, d);
    };
    for c in cases {
        verify(&c.input, c.expected);
    }
    let mut b = paragraph("  ", P);
    b.tag = CaptionTag::Figcaption;
    verify(&b, NotCaption);
    b.text = "An example".into();
    verify(&b, GenericCaption);
    verify(&paragraph("The shore", P), NotCaption);
    verify(&paragraph("Table 2. Waves", Img), NotCaption);
    assert_eq!(visited.len(), 2 * NODES.len());
}

#[test]
fn require_matching_neighbors_and_exclude_references() {
    for (label, tag, role) in [
        ("图一 海岸", Img, FigureCaption),
        ("FIG. 2.3 — Waves", Img, FigureCaption),
        ("表格 １-２ 数据", Table, TableCaption),
        ("Listing 3.4", Pre, ListingCaption),
        ("代码清单 3.2：示例", Code, ListingCaption),
        ("Listing 1. How to count", Blockquote, ListingCaption),
    ] {
        let mut b = paragraph(label, tag);
        assert_eq!(CaptionClassifier.classify(&b), role);
        b.previous = b.next.take();
        assert_eq!(CaptionClassifier.classify(&b), role);
        b.previous = None;
        assert_eq!(CaptionClassifier.classify(&b), NotCaption);
    }
    for (text, tag) in [
        ("表2-1中的数据", Table),
        ("Listing 1.2 demonstrates how it works.", Pre),
        ("代码清单1.2中的内容", Pre),
        ("Figure 2.2 shows a cove.", Img),
        ("图 3 所示的变化", Img),
        ("Table 2 lists the heights.", Table),
        ("Chapter 5", Img),
        ("Table of contents", Table),
    ] {
        assert_eq!(
            CaptionClassifier.classify(&paragraph(text, tag)),
            NotCaption,
            "{text}"
        );
    }
}

#[test]
fn context_style_and_exclusions() {
    let mut b = paragraph("The shore", Img);
    b.alignment = Alignment::Center;
    b.font_size_ratio = 0.9;
    assert_eq!(CaptionClassifier.classify(&b), FigureCaption);
    b.text.push('.');
    assert_eq!(CaptionClassifier.classify(&b), NotCaption);
    b.shared_figure = true;
    assert_eq!(CaptionClassifier.classify(&b), FigureCaption);
    for s in [
        "Source: Coastal survey",
        "资料来源：观测站",
        "© Coast",
        "Note: see also Figure 1",
    ] {
        b.text = s.into();
        assert_eq!(CaptionClassifier.classify(&b), NotCaption);
    }
    b.text = "图 2.1 海湾".into();
    b.toc_match = true;
    assert_eq!(CaptionClassifier.classify(&b), NotCaption);
}

#[test]
fn cli_reports_the_selected_public_task() {
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_semantia"))
        .args(["eval", "--task", "captions", "--examples"])
        .output()
        .unwrap();
    assert!(result.status.success());
    assert!(
        String::from_utf8(result.stdout)
            .unwrap()
            .contains("Passed 12/12")
    );
}
