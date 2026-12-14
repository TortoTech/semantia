//! Exact-match evaluation with stable case identifiers for regression checks.

use crate::Classifier;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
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

impl<P> Default for Report<P> {
    fn default() -> Self {
        Self {
            total: 0,
            mismatches: Vec::new(),
        }
    }
}

impl<P: PartialEq> Report<P> {
    /// Record a prediction, returning whether it matched the expected value.
    pub fn record(&mut self, id: String, expected: P, actual: P) -> bool {
        self.total += 1;
        if actual == expected {
            return true;
        }
        self.mismatches.push(Mismatch {
            id,
            expected,
            actual,
        });
        false
    }
}

/// Consume cases one at a time and retain only the differences.
pub fn evaluate<C: Classifier>(
    classifier: &C,
    cases: impl IntoIterator<Item = Case<C::Input, C::Prediction>>,
) -> Report<C::Prediction>
where
    C::Prediction: PartialEq,
{
    let mut report = Report::default();
    for Case {
        id,
        input,
        expected,
    } in cases
    {
        report.record(id, expected, classifier.classify(&input));
    }
    report
}
