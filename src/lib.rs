pub mod types;
pub mod error;
pub mod parser;
pub mod datamodel;
pub mod state_machine;
pub mod executor;

pub use parser::parse_scxml;
pub use state_machine::StateMachine;
pub use executor::AsyncExecutor;
pub use types::{Event, StateId, ScxmlDocument};
pub use error::{ScxmlError, Result};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_scxml() {
        let xml = r#"<?xml version="1.0"?>
<scxml xmlns="http://www.w3.org/2005/07/scxml" initial="State1" version="1.0">
  <state id="State1">
    <transition event="go" target="State2"/>
  </state>
  <state id="State2">
    <final/>
  </state>
</scxml>"#;

        let result = parse_scxml(xml);
        assert!(result.is_ok());
        let doc = result.unwrap();
        assert_eq!(doc.initial.0, "State1");
    }

    #[test]
    fn test_state_machine_creation() {
        let xml = r#"<?xml version="1.0"?>
<scxml xmlns="http://www.w3.org/2005/07/scxml" initial="State1" version="1.0">
  <state id="State1"/>
</scxml>"#;

        let doc = parse_scxml(xml).unwrap();
        let machine = StateMachine::new(doc);
        assert!(machine.is_ok());
    }
}

