use scxml_interpreter::{parse_scxml, StateMachine, AsyncExecutor, Event};
use tokio::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let xml = r#"<?xml version="1.0"?>
<scxml xmlns="http://www.w3.org/2005/07/scxml" initial="Initial" version="1.0">
  <state id="Initial">
    <transition event="next" target="Processing"/>
  </state>
  
  <state id="Processing">
    <transition event="complete" target="Final"/>
  </state>
  
  <state id="Final">
    <final/>
  </state>
</scxml>"#;

    let doc = parse_scxml(xml)?;
    let machine = StateMachine::new(doc)?;
    let executor = AsyncExecutor::new(machine);

    executor.initialize().await?;

    println!("State: {}", executor.current_state_name().await);

    // Queue events asynchronously
    executor.queue_event(Event::new("next")).await;
    executor.step().await?;

    println!("State: {}", executor.current_state_name().await);

    executor.queue_event(Event::new("complete")).await;
    executor.step().await?;

    println!("Final state: {}", executor.current_state_name().await);

    Ok(())
}

