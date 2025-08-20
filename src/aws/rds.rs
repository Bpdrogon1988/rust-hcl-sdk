use crate::aws::{AwsResource, AwsDeploymentResult};
use crate::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RdsInstance {
    pub engine: String,
    pub instance_class: String,
    pub allocated_storage: i32,
    pub db_name: String,
    pub username: String,
    pub password: String,
    pub vpc_security_group_ids: Vec<String>,
    pub db_subnet_group_name: Option<String>,
    pub backup_retention_period: i32,
    pub multi_az: bool,
    pub tags: HashMap<String, String>,
}

pub async fn create_instance(resource: &AwsResource) -> Result<AwsDeploymentResult> {
    println!("🗄️  Creating RDS instance: {}", resource.name);
    
    // Parse RDS configuration
    let rds_config = parse_rds_config(&resource.config)?;
    
    // Simulate RDS instance creation
    let db_instance_id = format!("db-{}", uuid::Uuid::new_v4().to_string().replace("-", "").chars().take(8).collect::<String>());
    let db_arn = format!("arn:aws:rds:us-west-2:123456789012:db:{}", db_instance_id);
    
    println!("✅ RDS instance created successfully!");
    println!("   Instance ID: {}", db_instance_id);
    println!("   Engine: {}", rds_config.engine);
    println!("   Instance Class: {}", rds_config.instance_class);
    println!("   Database Name: {}", rds_config.db_name);
    println!("   Multi-AZ: {}", rds_config.multi_az);
    
    Ok(AwsDeploymentResult {
        success: true,
        resource_id: Some(db_instance_id),
        arn: Some(db_arn),
        outputs: HashMap::new(),
        errors: Vec::new(),
    })
}

pub async fn delete_instance(resource: &AwsResource) -> Result<AwsDeploymentResult> {
    println!("🗑️  Deleting RDS instance: {}", resource.name);
    
    // Simulate RDS instance deletion
    println!("✅ RDS instance deleted successfully!");
    
    Ok(AwsDeploymentResult {
        success: true,
        resource_id: None,
        arn: None,
        outputs: HashMap::new(),
        errors: Vec::new(),
    })
}

fn parse_rds_config(config: &HashMap<String, serde_json::Value>) -> Result<RdsInstance> {
    let engine = config.get("engine")
        .and_then(|v| v.as_str())
        .unwrap_or("mysql")
        .to_string();
    
    let instance_class = config.get("instance_class")
        .and_then(|v| v.as_str())
        .unwrap_or("db.t3.micro")
        .to_string();
    
    let allocated_storage = config.get("allocated_storage")
        .and_then(|v| v.as_i64())
        .unwrap_or(20) as i32;
    
    let db_name = config.get("db_name")
        .and_then(|v| v.as_str())
        .unwrap_or("mydb")
        .to_string();
    
    let username = config.get("username")
        .and_then(|v| v.as_str())
        .unwrap_or("admin")
        .to_string();
    
    let password = config.get("password")
        .and_then(|v| v.as_str())
        .unwrap_or("password123")
        .to_string();
    
    let vpc_security_group_ids = config.get("vpc_security_group_ids")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(|v| v.as_str()).map(|s| s.to_string()).collect())
        .unwrap_or_default();
    
    let db_subnet_group_name = config.get("db_subnet_group_name")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    
    let backup_retention_period = config.get("backup_retention_period")
        .and_then(|v| v.as_i64())
        .unwrap_or(7) as i32;
    
    let multi_az = config.get("multi_az")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    
    let tags = config.get("tags")
        .and_then(|v| v.as_object())
        .map(|obj| obj.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string()))).collect())
        .unwrap_or_default();
    
    Ok(RdsInstance {
        engine,
        instance_class,
        allocated_storage,
        db_name,
        username,
        password,
        vpc_security_group_ids,
        db_subnet_group_name,
        backup_retention_period,
        multi_az,
        tags,
    })
}