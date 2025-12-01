use crate::error::{Result, ScxmlError};
use crate::types::*;
use quick_xml::de::from_str;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Deserialize, Serialize)]
struct XmlState {
    #[serde(rename = "@id")]
    id: String,
    
    #[serde(rename = "@initial")]
    initial: Option<String>,
    
    #[serde(default)]
    onentry: Vec<XmlOnEntry>,
    
    #[serde(default)]
    onexit: Vec<XmlOnExit>,
    
    #[serde(default)]
    transition: Vec<XmlTransition>,
    
    #[serde(default)]
    state: Vec<XmlState>,
    
    #[serde(rename = "@final")]
    final_state: Option<bool>,
}

#[derive(Debug, Deserialize, Serialize)]
struct XmlOnEntry {
    #[serde(default)]
    log: Vec<XmlLog>,
    
    #[serde(default)]
    assign: Vec<XmlAssign>,
}

#[derive(Debug, Deserialize, Serialize)]
struct XmlOnExit {
    #[serde(default)]
    log: Vec<XmlLog>,
}

#[derive(Debug, Deserialize, Serialize)]
struct XmlLog {
    #[serde(rename = "@expr")]
    expr: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct XmlAssign {
    #[serde(rename = "@location")]
    location: String,
    
    #[serde(rename = "@expr")]
    expr: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct XmlTransition {
    #[serde(rename = "@event")]
    event: Option<String>,
    
    #[serde(rename = "@cond")]
    cond: Option<String>,
    
    #[serde(rename = "@target")]
    target: String,
}

#[derive(Debug, Deserialize, Serialize)]
struct XmlScxml {
    #[serde(rename = "@initial")]
    initial: String,
    
    #[serde(default)]
    datamodel: Vec<XmlDataModel>,
    
    #[serde(default)]
    state: Vec<XmlState>,
}

#[derive(Debug, Deserialize, Serialize)]
struct XmlDataModel {
    #[serde(rename = "@id")]
    id: String,
    
    #[serde(rename = "@expr")]
    expr: Option<String>,
}

/// Parse SCXML XML string into a document
pub fn parse_scxml(xml_content: &str) -> Result<ScxmlDocument> {
    let scxml: XmlScxml = from_str(xml_content)
        .map_err(|e| ScxmlError::XmlError(e.to_string()))?;

    let mut states = HashMap::new();
    let mut datamodel = HashMap::new();

    // Parse datamodel
    for data in scxml.datamodel {
        let value = data.expr
            .map(|e| parse_json_expr(&e))
            .transpose()?
            .unwrap_or(serde_json::Value::Null);
        datamodel.insert(data.id, value);
    }

    // Parse states recursively
    for state in scxml.state {
        parse_state(&state, &mut states)?;
    }

    Ok(ScxmlDocument {
        initial: StateId(scxml.initial),
        datamodel,
        states,
    })
}

fn parse_state(xml_state: &XmlState, states: &mut HashMap<StateId, State>) -> Result<()> {
    let state_id = StateId(xml_state.id.clone());
    
    let mut on_entry = Vec::new();
    for entry in &xml_state.onentry {
        for log in &entry.log {
            if let Some(expr) = &log.expr {
                on_entry.push(Action::Log(expr.clone()));
            }
        }
        for assign in &entry.assign {
            let value = assign.expr
                .as_ref()
                .map(|e| parse_json_expr(e))
                .transpose()?
                .unwrap_or(serde_json::Value::Null);
            on_entry.push(Action::Assign {
                location: assign.location.clone(),
                value,
            });
        }
    }

    let mut transitions = Vec::new();
    for trans in &xml_state.transition {
        transitions.push(Transition {
            event: trans.event.clone(),
            cond: trans.cond.clone(),
            target: StateId(trans.target.clone()),
            actions: vec![],
        });
    }

    let state = State {
        id: state_id.clone(),
        states: vec![],
        transitions,
        on_entry,
        on_exit: vec![],
        is_final: xml_state.final_state.unwrap_or(false),
    };

    states.insert(state_id, state);
    Ok(())
}

fn parse_json_expr(expr: &str) -> Result<serde_json::Value> {
    serde_json::from_str(expr)
        .map_err(|e| ScxmlError::ExpressionError(e.to_string()))
}

