# Semantia

Semantia is a standalone Rust library and CLI for semantic classification
and evaluation of digital books. It evaluates nine tasks independently, from
chapter structure and body text to captions and notes. All classifiers run
locally without AI.

## Run an evaluation

```sh
cargo run --locked -- eval
cargo run --locked -- eval --examples
cargo run --locked -- eval path/to/cases
cargo run --locked -- eval --task captions
cargo run --locked -- eval --task captions --examples
cargo run --locked -- eval --task captions path/to/cases
cargo run --locked -- eval --task attributions --examples
cargo run --locked -- eval --task lists --examples
cargo run --locked -- eval --task quotes --examples
cargo run --locked -- eval --task ordinals --examples
cargo run --locked -- eval --task separators --examples
cargo run --locked -- eval --task definitions --examples
cargo run --locked -- eval --task footnotes --examples
cargo test --locked
```

The default command reads `test-data/headings/` relative to the working
directory. If that directory is absent it runs the eight synthetic examples
in [fixtures/headings.json](fixtures/headings.json). Use `--examples` to
select those examples explicitly. The CLI prints the selected dataset and
each expected and predicted role. On a mismatch it also prints the text,
style, context and decisive rules. Exit codes are 0 for success, 1 for a
mismatch and 2 for a usage or dataset error.

## Add a local heading case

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

## Heading classification

Use `HeadingClassifier.classify(&block)` with the `Classifier` trait in
scope to get a role, or `HeadingClassifier.explain(&block)` for the rules
behind the decision. Nonempty native headings and verified TOC matches
take priority. For other paragraphs, the classifier filters common captions,
credits and sentence endings, then checks for centered bold titles or
uppercase labels followed by prose. It does not infer heading levels,
join multiple blocks, parse EPUBs or compute CSS.

## Caption classification

Use `CaptionClassifier.classify(&input)` with a `CaptionInput` and the
`Classifier` trait in scope. The result is one of `figure_caption`,
`table_caption`, `listing_caption`, `generic_caption` or `not_caption`.
Use `explain` for decisive rules and `trace` for every visited condition.
A negative prediction leaves the block’s other roles undecided.

Save one case per file in `test-data/captions/`. When the directory is
absent or `--examples` is set, the caption task runs the 12 public cases
in [fixtures/captions.json](fixtures/captions.json).

```json
{
  "id": "listing-above-pre",
  "input": {
    "tag": "p",
    "text": "Listing 1.2 Calculating tidal range",
    "bold_ratio": 1.0,
    "font_size_ratio": 0.95,
    "alignment": "center",
    "toc_match": false,
    "previous": { "tag": "p" },
    "next": { "tag": "pre" },
    "shared_figure": false
  },
  "expected": "listing_caption"
}
```

Supply the nearest effective block on each side, skipping empty wrappers.
Omit a missing neighbor or use null. Use `p` for ordinary surrounding text.
Use `img`, `table`, `pre`, `code` or `blockquote` for potential targets.
Set `shared_figure` only for an image and text in the same figure container.
The classifier never reads publisher classes or data attributes.

* A nonempty HTML `caption` identifies a table caption. A `figcaption`
  identifies a figure caption next to an image and a generic caption otherwise.
* Heading tags, verified TOC matches, and explicit credit or note prefixes
  protect ordinary candidates from being assigned a caption role.
* A numbered label needs a matching neighbor. Common references in running
  text such as “Figure 1 shows” are excluded. A listing label does not
  classify its target as code or identify a programming language.
* An unnumbered paragraph needs an adjacent image and at most 80 characters.
  It must either share a figure container or be centered at up to 0.95× body
  size without final sentence punctuation. These thresholds are initial
  heuristics. The classifier does not attach or merge blocks.

## Passage classification

The seven classifiers share `Passage` input and return independent predictions.
Each supports `classify`, `explain` and `trace`. Each public dataset has eight
synthetic examples. For private evaluation, put one JSON case per file in
`test-data/<task>/`, using the CLI task name.

| Task | Classifier | Possible results |
| --- | --- | --- |
| [Sources and credits](https://tortotech.github.io/semantia/#attributions) | `AttributionClassifier` | `media_source`, `quote_credit`, `not_attribution` |
| [List items](https://tortotech.github.io/semantia/#lists) | `ListClassifier` | `ordered`, `unordered`, `not_list` |
| [Quotations](https://tortotech.github.io/semantia/#quotes) | `QuoteClassifier` | `quote`, `not_quote`, `undecided` |
| [Chapter numbers](https://tortotech.github.io/semantia/#ordinals) | `HeadingOrdinalClassifier` | `heading_ordinal`, `not_ordinal` |
| [Separators](https://tortotech.github.io/semantia/#separators) | `SeparatorClassifier` | `rule`, `symbols`, `ornament`, `spacing`, `not_separator` |
| [Definition lists](https://tortotech.github.io/semantia/#definitions) | `DefinitionClassifier` | `term`, `description`, `glossary_entry`, `not_definition` |
| [Footnotes](https://tortotech.github.io/semantia/#footnotes) | `FootnoteClassifier` | `footnote`, `endnote`, `note_section`, `not_footnote` |

```json
{
  "id": "local-quote-01",
  "input": {
    "tag": "p",
    "text": "Read the water before you launch.",
    "inset_px": 32,
    "next": { "tag": "p", "text": "— A. North", "alignment": "right" }
  },
  "expected": "quote"
}
```

Use the nearest neighbors in the same reading scope. Omit unrelated or missing
neighbors. Each neighbor has a tag and optional text, alignment and inset.
The default container is `body`, the default alignment is `left` and the default
inset is zero. Supply whole-block start margin and padding in CSS pixels.
Ignore first-line indentation. Set `toc_match` for verified TOC entries and
`code_content` for an entire block marked as code. Both default to false.

* A source label needs an adjacent image, table or caption, or a shared figure
  or table container. A signature needs a quotation context. A short signature
  is limited to 120 characters and 18 whitespace-separated words.
* Native `li` elements use the enclosing `ol` or `ul`. Plain paragraphs need an
  adjacent matching bullet or consecutive ordinal. Set the container to
  `notes`, `references`, `nav`, `pre`, `figure`, `table` or `blockquote` to
  exclude those contexts from paragraph list inference. The result applies
  to one item and does not reconstruct nesting or merge blocks.
* An authored blockquote or paragraph inside it can establish a quotation.
  Exclude source and signature lines. In ordinary prose, require a block
  inset of at least 4 px and an immediately following right-aligned credit
  whose inset is no larger, allowing 0.5 px rounding. Preformatted and
  whole-block code candidates remain undecided. No model runs in this step.

### Optional evidence for structural tasks

The caller supplies normalized signals in `input.evidence`. Missing flags are
false. Omit unknown dimensions and roles. Rust callers can use
`StructuralEvidence::default()` when constructing a `Passage`.

* A standalone ordinal such as `Part IV`, `第二章` or `Appendix A` needs a
  nonnumeric title in `next`. Use a native heading or set `next_heading` for
  a separately confirmed paragraph or div. Flag page numbers with `page_marker`.
  Heading levels and block merging are outside this task.
* Separators include native rules, empty blocks with both `aria_hidden` and
  `visible_border`, repeated symbols and authored spacing. Set `authored_spacing`
  for a deliberate blank or an explicit gap around an ornament. A weak mark
  such as ◆ needs centering and either an adjacent rule or a gap between two
  prose paragraphs. For standalone images, supply `image_px` as [width, height]
  in CSS pixels and put alt text in `text`. A thin decoration needs empty alt
  text and no adjacent caption. Flag mixed text and media with `embedded_content`.
* Use container `dl` for native `dt` and `dd` blocks. Only a verified `glossary`
  container enables colon-based recognition of a compact term and definition.
  This classifier returns a role for one block and leaves pairing to the reader.
* Map explicit EPUB types or ARIA document roles to `note_role` on the block
  itself (`footnote`, `endnote`, `footnotes` or `endnotes`). Plural roles identify
  a collection. Without a role, a note body requires both `note_target` and
  `backlink` verified against the same reference. These linked bodies default
  to `footnote`. Inline reference markers are outside this task.

Keep real book excerpts and source notes under `test-data/`. Git and
Cargo packaging exclude this directory. Use synthetic inputs for public tests.

## [Explore the evaluation on GitHub Pages](https://tortotech.github.io/semantia/)

Switch between [headings](https://tortotech.github.io/semantia/#examples)
and [captions](https://tortotech.github.io/semantia/#captions), or open any of
the seven passage tasks above. The sidebar groups tasks by chapter structure,
body text and annotations. On narrow screens, use the grouped menu.
The public JSON groups the cases and graph for each task under
`tasks.<task>`. The displayed map, tide data and
code are illustrations. Only the features in each case enter classification.

Compare the original styling with the predicted role, filter cases by
outcome and expand the input, matched rules or raw JSON. The page is available
in English and Simplified Chinese. The heading page’s Torto v0.11.1 comparison is a historical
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
Rust source and observations for each case on either branch. From the cases view,
expand a decision path to inspect observations and thresholds in order.
[Example 004](https://tortotech.github.io/semantia/#rules/example-004/larger_font)
shows the font size check.

[Listing example](https://tortotech.github.io/semantia/#captions/rules/caption-006/numbered)
shows the numbered caption branch.

The graphs in `src/classifier/{heading,caption}/graph.rs` and
the individual passage classifier modules drive classification and report
generation. `HeadingClassifier.trace(&block)` returns the decision
and the steps actually evaluated. Normal classification and `explain` skip
trace collection. A false condition can be part of a correct prediction.
An early return leaves subsequent steps unvisited.

Node coverage counts visited conditions. Branch coverage counts the distinct
yes and no outcomes taken across the public examples, with two possible
outcomes per condition. Neither measure includes private cases or unit tests.
The site uses a local copy of Dagre 1.1.5 for layout. Its license and the
Graphlib license are included in `docs/vendor/LICENSE.txt`.
