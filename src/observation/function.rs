use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::models::{Action, ModelClock, ModelContext, ModelVar, Label};

#[derive(Debug, Default, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VarPolicy {
    #[default]
    SumVars,
    MaxVar,
    UnitVar,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ObservationFunction {
    pub vars : HashMap<Label, Label>,
    pub clocks : HashMap<Label, Label>,
    pub actions : HashMap<Label, Label>,
    #[serde(default)]
    pub var_policy : VarPolicy,
}

#[derive(Debug, Default, Clone)]
pub struct ObservationLinks {
    pub vars : HashMap<ModelVar, ModelVar>,
    pub clocks : HashMap<ModelClock, ModelClock>,
    pub actions : HashMap<Action, Action>
}

#[derive(Debug, Default, Clone)]
pub struct ObservationContext {
    pub source : ModelContext,
    pub observed : ModelContext,
    pub links : ObservationLinks
}

impl ObservationFunction {

    pub fn generate_context(&self, source : ModelContext) -> ObservationContext {
        let observed = self.observe_context(&source);
        let links = self.get_links(&source, &observed);
        ObservationContext { source, observed, links }
    }

    pub fn get_links(&self, source : &ModelContext, dest : &ModelContext) -> ObservationLinks {
        let mut links = ObservationLinks::default();
        for var in source.get_vars() {
            let Some(observed) = self.vars.get(&var.name) else {
                continue;
            };
            links.vars.insert(var.clone(), dest.get_var(observed).unwrap());
        }
        for clock in source.get_clocks() {
            let Some(observed) = self.clocks.get(&clock.name) else {
                continue;
            };
            links.clocks.insert(clock.clone(), dest.get_clock(observed).unwrap());
        }
        for (l,action) in source.get_actions() {
            let Some(observed) = self.actions.get(l) else {
                continue;
            };
            links.actions.insert(action.clone(), dest.get_action(observed).unwrap());
        }
        links
    }

    pub fn observe_context(&self, source : &ModelContext) -> ModelContext {
        let mut context = ModelContext::new();
        for _ in 0..source.n_models() {
            context.new_model();
        }
        for _ in 0..source.n_storages() {
            context.add_storage();
        }
        for var in source.get_vars() {
            let Some(observed_label) = self.vars.get(&var.name).cloned() else {
                continue;
            };
            context.get_or_add_var(observed_label, var.get_type());
        }
        for clock in source.get_clocks() {
            let Some(observed_label) = self.clocks.get(&clock.name).cloned() else {
                continue;
            };
            context.get_or_add_clock(observed_label);
        }
        for (action_name, _) in source.get_actions() {
            let Some(observed_label) = self.actions.get(action_name).cloned() else {
                continue;
            };
            context.get_or_add_action(observed_label);
        }
        context
    }

}
