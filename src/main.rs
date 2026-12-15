use std::{env, error::Error, fs, path::Path, process::ExitCode};

use semantia::{
    Block, CaptionClassifier, CaptionInput, HeadingClassifier,
    eval::{Case, Report, SampleInput, validate},
};

use serde::{Serialize, de::DeserializeOwned};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

const HELP: &str = "Usage: semantia eval [--task headings|captions|attributions|lists|quotes|ordinals|separators|definitions|footnotes] [DIRECTORY | --examples]
  Read one JSON case per file. Default task is headings.
  Use test-data/<task> if present, otherwise bundled examples.";

fn load_directory<T: DeserializeOwned>(dir: &Path) -> Result<Vec<T>> {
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

fn run<I, P>(
    task: &str,
    dataset: Option<&str>,
    fixtures: &str,
    explain: impl Fn(&I) -> (P, &'static [&'static str]),
) -> Result<ExitCode>
where
    I: DeserializeOwned + SampleInput + Serialize,
    P: DeserializeOwned + Copy + PartialEq + std::fmt::Debug,
{
    let local = format!("test-data/{task}");
    let dir = match dataset {
        Some("--examples") => None,
        Some(name) => Some(name),
        None => Path::new(&local).try_exists()?.then_some(local.as_str()),
    };
    let cases: Vec<Case<I, P>> = match dir {
        Some(name) => load_directory(Path::new(name))?,
        None => serde_json::from_str(fixtures)?,
    };
    validate(&cases)?;
    println!(
        "Semantia · {task} evaluation · {}\n",
        dir.unwrap_or("bundled examples")
    );
    println!("{:<18} {:<16} {:<16} Result", "ID", "Expected", "Actual");
    let mut report = Report::default();
    for Case {
        id,
        input,
        expected,
    } in cases
    {
        let (actual, rules) = explain(&input);
        print!(
            "{id:<18} {:<16} {:<16} ",
            format!("{expected:?}"),
            format!("{actual:?}")
        );
        if report.record(id, expected, actual) {
            println!("PASS");
        } else {
            println!("FAIL");
            println!("  Input: {}", serde_json::to_string(&input)?);
            println!("  Rules: {}", rules.join(", "));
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

fn dispatch(args: &[String]) -> Result<ExitCode> {
    let (task, rest) = match args {
        [flag, task, rest @ ..] if flag == "--task" => (task.as_str(), rest),
        _ => ("headings", args),
    };
    let data = match rest {
        [] => None,
        [s] if s == "--examples" || !s.starts_with('-') => Some(s.as_str()),
        _ => return Err(HELP.into()),
    };
    macro_rules! passage {
        ($name:literal, $classifier:ident) => {
            run(
                task,
                data,
                include_str!(concat!("../fixtures/", $name, ".json")),
                |b: &semantia::Passage| {
                    let d = semantia::$classifier.explain(b);
                    (d.role, d.rules)
                },
            )
        };
    }
    match task {
        "headings" => run(
            task,
            data,
            include_str!("../fixtures/headings.json"),
            |b: &Block| {
                let d = HeadingClassifier.explain(b);
                (d.role, d.rules)
            },
        ),
        "captions" => run(
            task,
            data,
            include_str!("../fixtures/captions.json"),
            |b: &CaptionInput| {
                let d = CaptionClassifier.explain(b);
                (d.role, d.rules)
            },
        ),
        "attributions" => passage!("attributions", AttributionClassifier),
        "lists" => passage!("lists", ListClassifier),
        "quotes" => passage!("quotes", QuoteClassifier),
        "ordinals" => passage!("ordinals", HeadingOrdinalClassifier),
        "separators" => passage!("separators", SeparatorClassifier),
        "definitions" => passage!("definitions", DefinitionClassifier),
        "footnotes" => passage!("footnotes", FootnoteClassifier),
        _ => Err(HELP.into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [] => println!("{HELP}"),
        [arg] if matches!(arg.as_str(), "--help" | "-h") => println!("{HELP}"),
        [cmd, rest @ ..] if cmd == "eval" => {
            return dispatch(rest).unwrap_or_else(|e| {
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
