use std::{collections::HashSet, env, error::Error, fs, path::Path, process::ExitCode};

use semantia::{
    Block, HeadingClassifier, Role,
    eval::{Case, Report},
};

type Sample = Case<Block, Role>;
type Result<T> = std::result::Result<T, Box<dyn Error>>;

const LOCAL: &str = "test-data/headings";
const HELP: &str = "Usage: semantia eval [DIRECTORY | --examples]
  Read one JSON case per file from DIRECTORY.
  By default, use test-data/headings if present, otherwise bundled examples.";

fn load_directory(dir: &Path) -> Result<Vec<Sample>> {
    let mut paths = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    paths.retain(|p| p.extension().is_some_and(|ext| ext == "json"));
    paths.sort();
    let mut cases = Vec::new();
    for path in paths {
        let data = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        cases.push(serde_json::from_slice(&data).map_err(|e| format!("{}: {e}", path.display()))?);
    }
    Ok(cases)
}

fn validate(cases: &[Sample]) -> Result<()> {
    if cases.is_empty() {
        return Err("no JSON cases found".into());
    }
    let mut ids = HashSet::new();
    for case in cases {
        if case.id.trim().is_empty() || case.id.chars().any(char::is_control) {
            return Err("expected a nonempty, single-line case ID".into());
        }
        if !ids.insert(&case.id) {
            return Err(format!("duplicate case ID {}", case.id).into());
        }
        if !(0.0..=1.0).contains(&case.input.bold_ratio)
            || !case.input.font_size_ratio.is_finite()
            || case.input.font_size_ratio <= 0.0
        {
            return Err(format!(
                "{}: expected bold_ratio in [0,1] and positive font_size_ratio",
                case.id
            )
            .into());
        }
    }
    Ok(())
}

fn run(dataset: Option<&str>) -> Result<ExitCode> {
    let dir = match dataset {
        Some("--examples") => None,
        Some(name) => Some(name),
        None => Path::new(LOCAL).try_exists()?.then_some(LOCAL),
    };
    let cases: Vec<Sample> = match dir {
        Some(name) => load_directory(Path::new(name))?,
        None => serde_json::from_str(include_str!("../fixtures/headings.json"))?,
    };
    validate(&cases)?;
    println!(
        "Semantia · Heading evaluation · {}\n",
        dir.unwrap_or("bundled examples")
    );
    println!("{:<18} {:<12} {:<12} Result", "ID", "Expected", "Actual");
    let mut report = Report::default();
    for Case {
        id,
        input,
        expected,
    } in cases
    {
        let decision = HeadingClassifier.explain(&input);
        let actual = decision.role;
        print!(
            "{id:<18} {:<12} {:<12} ",
            format!("{expected:?}"),
            format!("{actual:?}")
        );
        if report.record(id, expected, actual) {
            println!("PASS");
        } else {
            println!("FAIL");
            println!("  Text: {:?}", input.text);
            println!(
                "  {:?} · bold {:.0}% · size {:.2}x · {:?} · TOC match {} · followed by prose {}",
                input.tag,
                input.bold_ratio * 100.0,
                input.font_size_ratio,
                input.alignment,
                input.toc_match,
                input.next_is_prose
            );
            println!("  Rules: {}", decision.rules.join(", "));
        }
    }
    let passed = report.total - report.mismatches.len();
    println!(
        "\nPassed {passed}/{}   Accuracy {:.1}%",
        report.total,
        100.0 * passed as f64 / report.total as f64
    );
    Ok(if report.mismatches.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [] => println!("{HELP}"),
        [arg] if matches!(arg.as_str(), "--help" | "-h") => println!("{HELP}"),
        [cmd, rest @ ..] if cmd == "eval" && rest.len() <= 1 => {
            return run(rest.first().map(String::as_str)).unwrap_or_else(|e| {
                eprintln!("Evaluation error: {e}");
                ExitCode::from(2)
            });
        }
        _ => {
            eprintln!("{HELP}");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
