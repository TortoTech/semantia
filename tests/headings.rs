use semantia::{Alignment, Block, Classifier, HeadingClassifier, Role, Tag};

fn paragraph(text: &str) -> Block {
    Block {
        tag: Tag::P,
        text: text.into(),
        bold_ratio: 0.0,
        font_size_ratio: 1.0,
        alignment: Alignment::Left,
        toc_match: false,
        next_is_prose: true,
    }
}

#[test]
fn native_headings_and_toc_evidence_override_visual_filters() {
    let mut block = paragraph("An unexpected ending.");
    assert_eq!(HeadingClassifier.classify(&block), Role::Paragraph);
    for tag in [Tag::H1, Tag::H2, Tag::H3, Tag::H4, Tag::H5, Tag::H6] {
        block.tag = tag;
        assert_eq!(HeadingClassifier.classify(&block), Role::Heading);
    }
    block.tag = Tag::P;
    block.toc_match = true;
    assert_eq!(HeadingClassifier.explain(&block).rules, &["toc_match"]);
    block.text.clear();
    assert_eq!(HeadingClassifier.classify(&block), Role::Paragraph);
}

#[test]
fn centered_bold_text_requires_size_or_following_prose() {
    let mut block = paragraph("Looking closer");
    block.bold_ratio = 1.0;
    assert_eq!(HeadingClassifier.classify(&block), Role::Paragraph);
    block.alignment = Alignment::Center;
    assert_eq!(HeadingClassifier.classify(&block), Role::Heading);
    block.next_is_prose = false;
    assert_eq!(HeadingClassifier.classify(&block), Role::Paragraph);
    block.font_size_ratio = 1.1;
    assert_eq!(HeadingClassifier.classify(&block), Role::Heading);
    block.bold_ratio = 0.89;
    assert_eq!(HeadingClassifier.classify(&block), Role::Paragraph);
}

#[test]
fn captions_and_emphasis_survive_strong_style_cues() {
    for text in [
        "图一 海湾",
        "表 3 数据",
        "Figure 2.4  North shore",
        "TABLE 1",
        "Source: Field notes",
        "Keep this in mind.",
        "此处需要注意。",
    ] {
        let mut block = paragraph(text);
        block.alignment = Alignment::Center;
        block.bold_ratio = 1.0;
        block.font_size_ratio = 1.25;
        assert_eq!(
            HeadingClassifier.classify(&block),
            Role::Paragraph,
            "{text}"
        );
    }
}

#[test]
fn uppercase_needs_context_and_excludes_identifiers() {
    let mut block = paragraph("RISING WATER");
    assert_eq!(HeadingClassifier.classify(&block), Role::Heading);
    block.next_is_prose = false;
    assert_eq!(HeadingClassifier.classify(&block), Role::Paragraph);
    for text in ["USA", "MODEL AB123", "WWW.EXAMPLE.ORG", "123"] {
        assert_eq!(
            HeadingClassifier.classify(&paragraph(text)),
            Role::Paragraph
        );
    }
}
