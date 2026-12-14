use std::{env, process::ExitCode};

use semantia::{
    Classifier,
    eval::{Case, evaluate},
};

// Keep the smoke test's vocabulary out of the public classification API.
struct ExampleClassifier;

#[derive(Debug, PartialEq)]
enum Role {
    Heading,
    Caption,
    Undecided,
}

impl Classifier for ExampleClassifier {
    type Input = &'static str;
    type Prediction = Role;

    fn classify(&self, tag: &Self::Input) -> Role {
        match *tag {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => Role::Heading,
            "caption" | "figcaption" => Role::Caption,
            _ => Role::Undecided,
        }
    }
}

fn run_examples() -> ExitCode {
    let cases = [
        ("h2", Role::Heading),
        ("figcaption", Role::Caption),
        ("caption", Role::Caption),
        ("pre", Role::Undecided),
    ]
    .map(|(input, expected)| Case {
        id: input.into(),
        input,
        expected,
    });
    let report = evaluate(&ExampleClassifier, cases);
    for diff in &report.mismatches {
        eprintln!(
            "{} expected {:?}, got {:?}",
            diff.id, diff.expected, diff.actual
        );
    }
    println!(
        "Example cases passed {}/{}",
        report.total - report.mismatches.len(),
        report.total
    );
    if report.mismatches.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn main() -> ExitCode {
    const HELP: &str = "semantia eval    Run the bundled classification examples";
    let mut args = env::args().skip(1);
    match (args.next().as_deref(), args.next()) {
        (Some("eval"), None) => run_examples(),
        (None | Some("--help" | "-h"), None) => {
            println!("{HELP}");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("{HELP}");
            ExitCode::from(2)
        }
    }
}
