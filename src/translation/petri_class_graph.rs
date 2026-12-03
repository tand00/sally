use crate::models::{ContainedModel, Model, ModelObject, class_graph::ClassGraph, lbl, petri::PetriNet};

use super::{Translation, TranslationError, TranslationMeta, TranslationResult, TranslationType::SymbolicSpace};

use crate::log;

pub struct PetriClassGraphTranslation;

impl Translation for PetriClassGraphTranslation {

    fn get_meta(&self) -> TranslationMeta {
        TranslationMeta {
            name : lbl("PetriClassGraphTranslation"),
            description : String::from("Computes the class graph of a Time Petri Net"),
            input : lbl("TPN"),
            output : lbl("ClassGraph"),
            translation_type : SymbolicSpace,
        }
    }

    fn translate(&self, contained: ContainedModel) -> TranslationResult {
        log::pending("Computing Petri net Class graph...");
        let ContainedModel { model, mut context, initial_state } = contained;
        let petri: Option<&PetriNet> = model.as_any().downcast_ref::<PetriNet>();
        let Some(petri) = petri else {
            log::error("Unable to compute Class graph !");
            return Err(TranslationError(String::from("Cannot parse a Petri net from input parameter")));
        };
        let mut graph = ClassGraph::compute(petri, &initial_state);
        if graph.compile(&mut context).is_err() {
            log::error("Unable to compile Class graph !");
            return Err(TranslationError(String::from("Cannot compile Petri net class graph")));
        }
        log::positive("Class graph computed !");
        let mut initial_state = graph.classes[0].generate_image_state();
        initial_state.discrete.size_delta(graph.current_class.size());
        Ok(ContainedModel { 
            model: Box::new(graph), 
            context, 
            initial_state 
        })
    }

}
