 use std::{cmp::max, collections::{HashMap, HashSet}};

use function::{ObservationContext, ObservationFunction, VarPolicy};
use observable::Observable;

use crate::{computation::virtual_memory::EvaluationType, models::{Action, CompilationError, CompilationResult, Label, Model, ModelClock, ModelContext, ModelMeta, ModelObject, ModelState, ModelVar, class_graph::StateClass, lbl, time::ClockValue}, verification::{Verifiable, VerificationBound, smc::RandomRunIterator}};
use crate::log;

use super::{Translation, TranslationError, TranslationMeta, TranslationResult, TranslationType};

pub mod function;
pub mod observable;

pub struct PartialObservation<T : Model> {
    pub observation_function: ObservationFunction,
    pub obs_ctx: ObservationContext,
    pub model: T,
    pub initial_state: ModelState
}

impl<T : Model> PartialObservation<T> {

    pub fn new(obs : ObservationFunction, model: T) -> PartialObservation<T> {
        PartialObservation {
            observation_function: obs,
            obs_ctx: Default::default(),
            model,
            initial_state: Default::default()
        }
    }

    pub fn observe(&self, state : &ModelState) -> ModelState {
        state.observe(&self.obs_ctx, &self.observation_function)
    }

}