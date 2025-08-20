use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub name: String,
    pub config: HashMap<String, serde_json::Value>,
}

pub trait Provider {
    fn name(&self) -> &str;
    fn deploy(&self, config: &ProviderConfig) -> crate::Result<()>;
    fn validate(&self, config: &ProviderConfig) -> crate::Result<bool>;
}

pub struct AwsProvider {
    region: String,
}

impl AwsProvider {
    pub fn new(region: String) -> Self {
        Self { region }
    }
}

impl Provider for AwsProvider {
    fn name(&self) -> &str {
        "aws"
    }
    
    fn deploy(&self, _config: &ProviderConfig) -> crate::Result<()> {
        println!("Deploying to AWS in region: {}", self.region);
        Ok(())
    }
    
    fn validate(&self, _config: &ProviderConfig) -> crate::Result<bool> {
        println!("Validating AWS configuration");
        Ok(true)
    }
}

pub struct AzureProvider {
    subscription_id: String,
}

impl AzureProvider {
    pub fn new(subscription_id: String) -> Self {
        Self { subscription_id }
    }
}

impl Provider for AzureProvider {
    fn name(&self) -> &str {
        "azure"
    }
    
    fn deploy(&self, _config: &ProviderConfig) -> crate::Result<()> {
        println!("Deploying to Azure with subscription: {}", self.subscription_id);
        Ok(())
    }
    
    fn validate(&self, _config: &ProviderConfig) -> crate::Result<bool> {
        println!("Validating Azure configuration");
        Ok(true)
    }
}

pub struct GcpProvider {
    project_id: String,
}

impl GcpProvider {
    pub fn new(project_id: String) -> Self {
        Self { project_id }
    }
}

impl Provider for GcpProvider {
    fn name(&self) -> &str {
        "gcp"
    }
    
    fn deploy(&self, _config: &ProviderConfig) -> crate::Result<()> {
        println!("Deploying to GCP with project: {}", self.project_id);
        Ok(())
    }
    
    fn validate(&self, _config: &ProviderConfig) -> crate::Result<bool> {
        println!("Validating GCP configuration");
        Ok(true)
    }
}
