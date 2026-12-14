# Semantia

Semantia is a standalone Rust library and CLI for semantic classification
and evaluation of digital books. The first classifier decides whether a
single text block is a heading or a paragraph. It runs locally without AI.

## Run the heading evaluation

```sh
cargo run --locked -- eval
cargo run --locked -- eval --examples
cargo run --locked -- eval path/to/cases
cargo test --locked
```

The default command reads `test-data/headings/` relative to the working
directory. If that directory is absent it runs the eight synthetic examples
in [fixtures/headings.json](fixtures/headings.json). Use `--examples` to
select those examples explicitly. The CLI prints the selected dataset and
each expected and predicted role. On a mismatch it also prints the text,
style, context and decisive rules. Exit codes are 0 for success, 1 for a
mismatch and 2 for a usage or dataset error.

## Add a local case

Save one JSON object per file under `test-data/headings/` with a unique ID.

```json
{
  "id": "local-001",
  "input": {
    "tag": "p",
    "text": "A walk along the shore",
    "bold_ratio": 1.0,
    "font_size_ratio": 1.25,
    "alignment": "center",
    "toc_match": false,
    "next_is_prose": true
  },
  "expected": "heading"
}
```

The caller supplies the original block features before layout changes.
Use `p` or `h1` through `h6`, the fraction of visible text in bold (0–1),
a positive font size relative to nearby body text, and `left`, `center`,
`right` or `justify`. Set `toc_match` only when both the table of contents
destination and normalized label match. Set `next_is_prose` when ordinary
body text follows. The expected role is `heading` or `paragraph`.

## Classification

Use `HeadingClassifier.classify(&block)` with the `Classifier` trait in
scope to get a role, or `HeadingClassifier.explain(&block)` for the rules
behind the decision. Nonempty native headings and verified TOC matches
take priority. For other paragraphs, the classifier filters common captions,
credits and sentence endings, then checks for centered bold titles or
uppercase labels followed by prose. It does not infer heading levels,
join multiple blocks, parse EPUBs or compute CSS.

Keep real book excerpts and source notes under `test-data/`. Git and
Cargo packaging exclude this directory. Use synthetic inputs for public tests.

## [Explore the evaluation on GitHub Pages](https://tortotech.github.io/semantia/)

Compare the original styling with the predicted role, filter cases by
outcome and expand the input, matched rules or raw JSON. The page is available
in English and Simplified Chinese. Its Torto v0.11.1 comparison is a historical
check of eight private EPUB samples, separate from the synthetic evaluation.

To preview the site from the repository root, run

```sh
mkdir -p docs/generated
cargo run --locked --example generate_report > docs/generated/results.json
python3 -m http.server 8000 --bind 127.0.0.1 --directory docs
```

Open [the preview](http://127.0.0.1:8000/). The generator reads only the
bundled public fixtures, even when local samples exist. GitHub Actions
publishes the report from `main` and runs regression tests in a separate job.
A changed prediction appears on the page even if it fails the test.

## [Decision graph](https://tortotech.github.io/semantia/#rules)

Choose a case to highlight the path it took. Select a node for its condition,
Rust source, execution counts and cases on each branch. From the cases view,
expand a decision path to inspect observations and thresholds in order.
[Example 004](https://tortotech.github.io/semantia/#rules/example-004/larger_font)
shows the font size check.

The graph in `src/classifier/heading/graph.rs` drives classification and
report generation. `HeadingClassifier.trace(&block)` returns the decision
and the steps actually evaluated. Normal classification and `explain` skip
trace collection. A false condition can be part of a correct prediction.
An early return leaves subsequent steps unvisited.

Node coverage counts visited conditions. Branch coverage counts the distinct
yes and no outcomes taken across the public examples, with two possible
outcomes per condition. Neither measure includes private cases or unit tests.
The site uses a local copy of Dagre 1.1.5 for layout. Its license and the
Graphlib license are included in `docs/vendor/LICENSE.txt`.
