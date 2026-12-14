use semantia::{
    Classifier,
    eval::{Case, evaluate},
};

struct Identity;

impl Classifier for Identity {
    type Input = u8;
    type Prediction = u8;

    fn classify(&self, input: &u8) -> u8 {
        *input
    }
}

#[test]
fn keeps_only_differences_in_input_order() {
    let cases = [("b", 1, 2), ("match", 3, 3), ("a", 4, 5)].map(|(id, input, expected)| Case {
        id: id.into(),
        input,
        expected,
    });
    let report = evaluate(&Identity, cases);
    assert_eq!(report.total, 3);
    let diffs: Vec<_> = report
        .mismatches
        .iter()
        .map(|d| (d.id.as_str(), d.expected, d.actual))
        .collect();
    assert_eq!(diffs, [("b", 2, 1), ("a", 5, 4)]);
}

#[test]
fn empty_input_has_no_results() {
    let report = evaluate(&Identity, []);
    assert_eq!(report.total, 0);
    assert!(report.mismatches.is_empty());
}

#[test]
fn bundled_examples_pass() {
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_semantia"))
        .args(["eval", "--examples"])
        .output()
        .unwrap();
    let stdout = String::from_utf8(result.stdout).unwrap();
    assert!(result.status.success(), "{stdout}");
    assert!(stdout.contains("Passed 8/8"));
}
