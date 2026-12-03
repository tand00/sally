 mod petri_class_graph;
mod petri_partial_observation;
use std::fmt::Display;

pub use petri_class_graph::PetriClassGraphTranslation;
pub use petri_partial_observation::PetriPartialObservation;

use crate::models::{ContainedModel, Label, ModelObject, ModelState};

#[derive(Debug, Clone)]
pub struct TranslationError(pub String);
pub type TranslationResult = Result<ContainedModel, TranslationError>;
impl Display for TranslationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Translation error : {}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranslationType {
    SymbolicSpace,
    Simulation,
    Bisimulation
}

#[derive(Debug, Clone, PartialEq)]
pub struct TranslationMeta {
    pub name : Label,
    pub description : String,
    pub input : Label,
    pub output : Label,
    pub translation_type : TranslationType
}

pub trait Translation {

    fn translate(&self, contained: ContainedModel) -> TranslationResult;

    fn get_meta(&self) -> TranslationMeta;

}