use crate::types::*;
use crate::datamodel::DataModel;
use crate::error::{Result, ScxmlError};
use std::collections::VecDeque;
use tracing::{debug, info, error};

/// Core SCXML state machine executor
pub struct StateMachine {
    document: ScxmlDocument,
    current_state: StateId,
    datamodel: DataModel,
    event_queue: VecDeque<Event>,
    history: Vec<StateId>,
}

impl StateMachine {
    pub fn new(document: ScxmlDocument) -> Result<Self> {
        let initial_state = document.initial.clone();
        let datamodel = DataModel::from_initial(document.datamodel.clone());

        Ok(Self {
            document,
            current_state: initial_state,
            datamodel,
            event_queue: VecDeque::new(),
            history: Vec::new(),
        })
    }

    pub fn initialize(&mut self) -> Result<()> {
        info!("Initializing state machine to state: {:?}", self.current_state);
        
        // Execute on_entry actions for initial state
        if let Some(state) = self.document.states.get(&self.current_state) {
            for action in &state.on_entry {
                self.execute_action(action)?;
            }
        }
        
        Ok(())
    }

    pub fn queue_event(&mut self, event: Event) {
        debug!("Queuing event: {}", event.name);
        self.event_queue.push_back(event);
    }

    pub fn process_next_event(&mut self) -> Result<bool> {
        if let Some(event) = self.event_queue.pop_front() {
            debug!("Processing event: {}", event.name);
            self.handle_event(&event)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn handle_event(&mut self, event: &Event) -> Result<()> {
        let current_state = self.current_state.clone();
        
        if let Some(state) = self.document.states.get(&current_state) {
            // Find matching transition
            for transition in &state.transitions {
                if let Some(ref trans_event) = transition.event {
                    if trans_event == &event.name {
                        // Check condition if present
                        if let Some(ref cond) = transition.cond {
                            if !self.datamodel.evaluate_condition(cond)? {
                                continue; // Skip this transition
                            }
                        }

                        // Execute transition
                        return self.execute_transition(&current_state, transition, event);
                    }
                }
            }
        }

        debug!("No transition found for event: {}", event.name);
        Ok(())
    }

    fn execute_transition(
        &mut self,
        from_state: &StateId,
        transition: &Transition,
        event: &Event,
    ) -> Result<()> {
        info!("Transitioning from {:?} to {:?}", from_state, transition.target);

        // Execute on_exit actions
        if let Some(state) = self.document.states.get(from_state) {
            for action in &state.on_exit {
                self.execute_action(action)?;
            }
        }

        // Update current state
        self.history.push(self.current_state.clone());
        self.current_state = transition.target.clone();

        // Execute transition actions
        for action in &transition.actions {
            self.execute_action(action)?;
        }

        // Execute on_entry actions
        if let Some(state) = self.document.states.get(&self.current_state) {
            for action in &state.on_entry {
                self.execute_action(action)?;
            }
        }

        Ok(())
    }

    fn execute_action(&mut self, action: &Action) -> Result<()> {
        match action {
            Action::Log(message) => {
                info!("LOG: {}", message);
                Ok(())
            }
            Action::Assign { location, value } => {
                debug!("Assigning {} = {}", location, value);
                self.datamodel.assign(location, value.clone())?;
                Ok(())
            }
            Action::Send { event, target, delay } => {
                info!("Sending event: {} to {:?} with delay {:?}", event.name, target, delay);
                // In async context, this would be handled differently
                Ok(())
            }
            Action::Invoke { id, src, params } => {
                info!("Invoking external service: {} from {}", id, src);
                // Placeholder for async invocation
                Ok(())
            }
        }
    }

    pub fn current_state(&self) -> &StateId {
        &self.current_state
    }

    pub fn is_final(&self) -> Result<bool> {
        Ok(self.document.states
            .get(&self.current_state)
            .map(|s| s.is_final)
            .unwrap_or(false))
    }

    pub fn datamodel(&self) -> &DataModel {
        &self.datamodel
    }

    pub fn datamodel_mut(&mut self) -> &mut DataModel {
        &mut self.datamodel
    }

    pub fn has_pending_events(&self) -> bool {
        !self.event_queue.is_empty()
    }
}

