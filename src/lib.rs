//! Semantic classification and regression evaluation for digital books.

pub mod classifier;
pub mod document;
pub mod eval;

pub use classifier::Classifier;
pub use classifier::caption::{
    CaptionClassifier, CaptionInput, CaptionRole, CaptionTag, Neighbor, NeighborTag,
};
pub use classifier::heading::{Decision, HeadingClassifier, Role};
pub use classifier::{
    attribution::{AttributionClassifier, AttributionRole},
    list::{ListClassifier, ListRole},
    quote::{QuoteClassifier, QuoteRole},
};
pub use document::{Alignment, Block, Tag};
pub use document::{Container, ContextBlock, Passage, PassageTag};
