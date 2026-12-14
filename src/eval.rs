//! Exact-match evaluation with stable case identifiers for regression checks.

use crate::Classifier;

pub struct Case<I, P> {
    pub id: String,
    pub input: I,
    pub expected: P,
}

pub struct Mismatch<P> {
    pub id: String,
    pub expected: P,
    pub actual: P,
}

pub struct Report<P> {
    pub total: usize,
    pub mismatches: Vec<Mismatch<P>>,
}

/// Consume cases one at a time and retain only the differences.
pub fn evaluate<C: Classifier>(
    classifier: &C,
    cases: impl IntoIterator<Item = Case<C::Input, C::Prediction>>,
) -> Report<C::Prediction>
where
    C::Prediction: PartialEq,
{
    let mut report = Report {
        total: 0,
        mismatches: Vec::new(),
    };
    for Case {
        id,
        input,
        expected,
    } in cases
    {
        report.total += 1;
        let actual = classifier.classify(&input);
        if actual != expected {
            report.mismatches.push(Mismatch {
                id,
                expected,
                actual,
            });
        }
    }
    report
}
