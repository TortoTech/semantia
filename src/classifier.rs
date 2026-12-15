//! Classifiers choose their input granularity, from a single block to a chapter.

pub mod caption;
pub mod heading;

pub trait Classifier {
    type Input;
    type Prediction;

    fn classify(&self, input: &Self::Input) -> Self::Prediction;
}

pub mod attribution;
pub mod definition;
pub mod footnote;
pub mod list;
pub mod ordinal;
pub mod passage;
pub mod quote;
pub mod separator;
