use crate::state_machine::StateMachine;
use crate::types::Event;
use crate::error::Result;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::info;

/// Async executor for SCXML state machine
pub struct AsyncExecutor {
    machine: Arc<Mutex<StateMachine>>,
}

impl AsyncExecutor {
    pub fn new(machine: StateMachine) -> Self {
        Self {
            machine: Arc::new(Mutex::new(machine)),
        }
    }

    pub async fn initialize(&self) -> Result<()> {
        let mut m = self.machine.lock().await;
        m.initialize()
    }

    pub async fn queue_event(&self, event: Event) {
        let mut m = self.machine.lock().await;
        m.queue_event(event);
    }

    pub async fn run_to_completion(&self) -> Result<()> {
        loop {
            let mut m = self.machine.lock().await;
            
            if !m.process_next_event()? {
                break;
            }

            if m.is_final()? {
                info!("State machine reached final state");
                break;
            }
            
            drop(m); // Release lock between iterations
            tokio::task::yield_now().await;
        }

        Ok(())
    }

    pub async fn step(&self) -> Result<bool> {
        let mut m = self.machine.lock().await;
        m.process_next_event()
    }

    pub async fn current_state_name(&self) -> String {
        let m = self.machine.lock().await;
        m.current_state().0.clone()
    }

    pub async fn get_data(&self, name: &str) -> Option<serde_json::Value> {
        let m = self.machine.lock().await;
        m.datamodel().get(name).cloned()
    }

    pub async fn set_data(&self, name: impl Into<String>, value: serde_json::Value) {
        let mut m = self.machine.lock().await;
        m.datamodel_mut().set(name, value);
    }
}

