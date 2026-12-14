//! Generate a public report from the bundled synthetic fixtures only.
//! Classification failures are data. The separate test job flags regressions.
use semantia::classifier::heading::{ENTRY, LIMITS, NODES};
use semantia::{Block, HeadingClassifier, Role, eval::Case};
use serde_json::{Value, json};
use std::{collections::HashSet, error::Error};

fn main() -> Result<(), Box<dyn Error>> {
    let cases: Vec<Case<Block, Role>> =
        serde_json::from_str(include_str!("../fixtures/headings.json"))?;
    let mut ids = HashSet::new();
    let mut rows = Vec::<Value>::new();
    if cases.is_empty() {
        return Err("Missing public examples".into());
    }
    for case in &cases {
        if case.id.is_empty() || !ids.insert(&case.id) {
            return Err("Public case IDs must be nonempty and unique".into());
        }
        let (decision, trace) = HeadingClassifier.trace(&case.input);
        rows.push(json!({
            "id": case.id, "input": case.input, "expected": case.expected,
            "actual": decision.role, "rules": decision.rules, "trace": trace,
        }));
    }
    let report = json!({
        "version": env!("CARGO_PKG_VERSION"),
        "commit": std::env::var("GITHUB_SHA").ok(),
        "graph": {"entry": ENTRY, "nodes": NODES, "limits": LIMITS},
        "cases": rows,
    });
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
