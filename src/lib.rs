pub mod cli;
pub mod hcl;
pub mod deploy;
pub mod providers;
pub mod utils;
pub mod aws;

pub use cli::App;
pub use hcl::{HclParser, HclValidator, HclTransformer};
pub use deploy::{Deployer, DeploymentConfig, DeploymentResult};
pub use providers::{Provider, ProviderConfig};

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HclConfig {
    pub variables: HashMap<String, serde_json::Value>,
    pub resources: Vec<Resource>,
    pub outputs: HashMap<String, Output>,
    pub providers: HashMap<String, ProviderConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resource {
    pub name: String,
    pub resource_type: String,
    pub config: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Output {
    pub value: serde_json::Value,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentPlan {
    pub resources_to_create: Vec<Resource>,
    pub resources_to_update: Vec<Resource>,
    pub resources_to_delete: Vec<Resource>,
    pub estimated_cost: Option<f64>,
}

pub type Result<T> = anyhow::Result<T>;