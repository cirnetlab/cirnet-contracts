//! Revision-bound CircuitGraph 1.3 exchange and explicit historical migration.

mod migration;
mod model;
mod validation;

pub use migration::*;
pub use model::*;

use crate::wire_json;
use serde_json::Value;
use std::{fmt, sync::OnceLock};

pub const CIRCUIT_GRAPH_V13_SCHEMA: &str =
    include_str!("../../contracts/circuit-schema/circuit-v1.3.schema.json");
pub const MAX_GRAPH_BYTES: usize = 16 * 1024 * 1024;

/// A shape, reference, or bounded input violation in a canonical graph.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GraphError {
    pub path: String,
    pub message: String,
}

impl GraphError {
    /// Construct a diagnostic at a JSON Pointer path.
    pub fn new(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for GraphError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.path, self.message)
    }
}

impl std::error::Error for GraphError {}

impl CircuitGraphV13 {
    /// Parse an exchange graph with a fixed byte budget and lossless JSON parsing.
    pub fn parse(bytes: &[u8]) -> Result<Self, GraphError> {
        check_bytes(bytes.len())?;
        Self::from_value(
            wire_json::parse_unique(bytes)
                .map_err(|error| GraphError::new("", error.to_string()))?,
        )
    }

    /// Validate the authoritative schema and graph-level invariants.
    pub fn from_value(value: Value) -> Result<Self, GraphError> {
        check_shape(&value)?;
        Self::from_shape(&value)
    }

    pub(crate) fn from_shape(value: &Value) -> Result<Self, GraphError> {
        let graph = Self::deserialize_value(value)?;
        graph.check_semantics()?;
        Ok(graph)
    }

    fn deserialize_value(value: &Value) -> Result<Self, GraphError> {
        serde::Deserialize::deserialize(value)
            .map_err(|error| GraphError::new("", error.to_string()))
    }

    /// Validate graphs constructed or edited as Rust values.
    pub fn validate(&self) -> Result<(), GraphError> {
        let value =
            serde_json::to_value(self).map_err(|error| GraphError::new("", error.to_string()))?;
        check_shape(&value)?;
        self.check_semantics()
    }

    /// Write validated exchange bytes. Ordered records retain their authored order.
    pub fn to_bytes(&self) -> Result<Vec<u8>, GraphError> {
        self.validate()?;
        let bytes =
            serde_json::to_vec(self).map_err(|error| GraphError::new("", error.to_string()))?;
        check_bytes(bytes.len())?;
        Ok(bytes)
    }
}

fn check_bytes(length: usize) -> Result<(), GraphError> {
    if length > MAX_GRAPH_BYTES {
        return Err(GraphError::new(
            "",
            "CircuitGraph exceeds the exchange byte limit",
        ));
    }
    Ok(())
}

fn check_shape(value: &Value) -> Result<(), GraphError> {
    static VALIDATOR: OnceLock<Result<jsonschema::Validator, GraphError>> = OnceLock::new();
    let validator = VALIDATOR.get_or_init(|| {
        let schema = serde_json::from_str(CIRCUIT_GRAPH_V13_SCHEMA)
            .map_err(|error| GraphError::new("", error.to_string()))?;
        jsonschema::draft202012::new(&schema)
            .map_err(|error| GraphError::new("", error.to_string()))
    });
    validator
        .as_ref()
        .map_err(Clone::clone)?
        .validate(value)
        .map_err(|error| GraphError::new(error.instance_path().to_string(), error.to_string()))
}

/// Encode an opaque JSON value in stable object key order without rounding authored numbers.
pub fn encode_opaque_json(mut value: Value) -> String {
    value.sort_all_objects();
    value.to_string()
}
