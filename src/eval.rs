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

/// Common validation for CLI datasets and the published regression report.
pub trait SampleInput {
    fn style_ratios(&self) -> (f32, f32) {
        (0.0, 1.0)
    }
    fn validate_input(&self) -> Result<(), String> {
        let (bold, size) = self.style_ratios();
        if !(0.0..=1.0).contains(&bold) || !size.is_finite() || size <= 0.0 {
            return Err("expected bold_ratio in [0,1] and positive font_size_ratio".into());
        }
        Ok(())
    }
}
impl SampleInput for crate::Passage {
    fn validate_input(&self) -> Result<(), String> {
        for inset in std::iter::once(self.inset_px)
            .chain(self.previous.iter().chain(&self.next).map(|p| p.inset_px))
        {
            if !inset.is_finite() || inset < 0.0 {
                return Err("expected finite nonnegative inset_px".into());
            }
        }
        Ok(())
    }
}
impl SampleInput for crate::Block {
    fn style_ratios(&self) -> (f32, f32) {
        (self.bold_ratio, self.font_size_ratio)
    }
}
impl SampleInput for crate::CaptionInput {
    fn style_ratios(&self) -> (f32, f32) {
        (self.bold_ratio, self.font_size_ratio)
    }
}

pub fn validate<I: SampleInput, P>(cases: &[Case<I, P>]) -> Result<(), String> {
    if cases.is_empty() {
        return Err("no JSON cases found".into());
    }
    let mut ids = std::collections::HashSet::new();
    for case in cases {
        if case.id.trim().is_empty() || case.id.chars().any(char::is_control) {
            return Err("expected a nonempty, single-line case ID".into());
        }
        if !ids.insert(&case.id) {
            return Err(format!("duplicate case ID {}", case.id));
        }
        case.input
            .validate_input()
            .map_err(|e| format!("{}: {e}", case.id))?;
    }
    Ok(())
}
