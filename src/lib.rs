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
    definition::{DefinitionClassifier, DefinitionRole},
    footnote::{FootnoteClassifier, FootnoteRole},
    list::{ListClassifier, ListRole},
    ordinal::{HeadingOrdinalClassifier, HeadingOrdinalRole},
    quote::{QuoteClassifier, QuoteRole},
    separator::{SeparatorClassifier, SeparatorRole},
};
pub use document::{Alignment, Block, Tag};
pub use document::{Container, ContextBlock, NoteRole, Passage, PassageTag, StructuralEvidence};
