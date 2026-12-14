# Semantia

A semantic classification and evaluation engine for digital books.

Semantia is a standalone Rust crate. Its scope ends at classification.
Rendering and content generation stay in the consuming application.

- `semantia::classifier` defines the classifier interface. Each implementation
  specifies the input and prediction types.
- `semantia::eval` compares predictions with labeled examples by exact match
  and reports each mismatch with its case ID, expected value and actual value.

## Quick start

```sh
cargo test --locked
cargo run --locked -- eval
```

The CLI runs four synthetic examples with a small HTML tag classifier.
For example, a bare `pre` leaves the role undecided. These examples check
the evaluation pipeline only. Torto's heuristics and AI classification
have yet to be migrated.

Keep private books and local datasets in the ignored `test-data/` directory.
