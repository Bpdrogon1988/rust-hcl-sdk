use crate::aws::{AwsResource, AwsDeploymentResult};
use crate::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ec2Instance {
    pub instance_type: String,
    pub ami: String,
    pub key_name: Option<String>,
    pub security_groups: Vec<String>,
    pub subnet_id: Option<String>,
    pub user_data: Option<String>,
    pub tags: HashMap<String, String>,
}

pub async fn create_instance(resource: &AwsResource) -> Result<AwsDeploymentResult> {
    println!("🚀 Creating EC2 instance: {}", resource.name);
    
    // Parse EC2 configuration
    let instance_config = parse_ec2_config(&resource.config)?;
    
    // Simulate EC2 instance creation
    let instance_id = format!("i-{}", uuid::Uuid::new_v4().to_string().replace("-", "").chars().take(8).collect::<String>());
    
    println!("✅ EC2 instance created successfully!");
    println!("   Instance ID: {}", instance_id);
    println!("   Instance Type: {}", instance_config.instance_type);
    println!("   AMI: {}", instance_config.ami);
    
    Ok(AwsDeploymentResult {
        success: true,
        resource_id: Some(instance_id.clone()),
        arn: Some(format!("arn:aws:ec2:us-west-2:123456789012:instance/{}", instance_id)),
        outputs: HashMap::new(),
        errors: Vec::new(),
    })
}

pub async fn delete_instance(resource: &AwsResource) -> Result<AwsDeploymentResult> {
    println!("🗑️  Deleting EC2 instance: {}", resource.name);
    
    // Simulate EC2 instance deletion
    println!("✅ EC2 instance deleted successfully!");
    
    Ok(AwsDeploymentResult {
        success: true,
        resource_id: None,
        arn: None,
        outputs: HashMap::new(),
        errors: Vec::new(),
    })
}

fn parse_ec2_config(config: &HashMap<String, serde_json::Value>) -> Result<Ec2Instance> {
    let instance_type = config.get("instance_type")
        .and_then(|v| v.as_str())
        .unwrap_or("t3.micro")
        .to_string();
    
    let ami = config.get("ami")
        .and_then(|v| v.as_str())
        .unwrap_or("ami-12345678")
        .to_string();
    
    let key_name = config.get("key_name")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    
    let security_groups = config.get("security_groups")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(|v| v.as_str()).map(|s| s.to_string()).collect())
        .unwrap_or_default();
    
    let subnet_id = config.get("subnet_id")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    
    let user_data = config.get("user_data")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    
    let tags = config.get("tags")
        .and_then(|v| v.as_object())
        .map(|obj| obj.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string()))).collect())
        .unwrap_or_default();
    
    Ok(Ec2Instance {
        instance_type,
        ami,
        key_name,
        security_groups,
        subnet_id,
        user_data,
        tags,
    })
}