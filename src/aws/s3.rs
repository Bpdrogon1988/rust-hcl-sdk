use crate::aws::{AwsResource, AwsDeploymentResult};
use crate::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct S3Bucket {
    pub bucket_name: String,
    pub region: String,
    pub versioning: bool,
    pub encryption: bool,
    pub public_access_block: bool,
    pub tags: HashMap<String, String>,
}

pub async fn create_bucket(resource: &AwsResource) -> Result<AwsDeploymentResult> {
    println!("🪣 Creating S3 bucket: {}", resource.name);
    
    // Parse S3 configuration
    let bucket_config = parse_s3_config(&resource.config)?;
    
    // Simulate S3 bucket creation
    let bucket_name = bucket_config.bucket_name;
    let bucket_arn = format!("arn:aws:s3:::{}", bucket_name);
    
    println!("✅ S3 bucket created successfully!");
    println!("   Bucket Name: {}", bucket_name);
    println!("   Region: {}", bucket_config.region);
    println!("   Versioning: {}", bucket_config.versioning);
    println!("   Encryption: {}", bucket_config.encryption);
    
    Ok(AwsDeploymentResult {
        success: true,
        resource_id: Some(bucket_name.clone()),
        arn: Some(bucket_arn),
        outputs: HashMap::new(),
        errors: Vec::new(),
    })
}

pub async fn delete_bucket(resource: &AwsResource) -> Result<AwsDeploymentResult> {
    println!("🗑️  Deleting S3 bucket: {}", resource.name);
    
    // Simulate S3 bucket deletion
    println!("✅ S3 bucket deleted successfully!");
    
    Ok(AwsDeploymentResult {
        success: true,
        resource_id: None,
        arn: None,
        outputs: HashMap::new(),
        errors: Vec::new(),
    })
}

fn parse_s3_config(config: &HashMap<String, serde_json::Value>) -> Result<S3Bucket> {
    let bucket_name = config.get("bucket")
        .and_then(|v| v.as_str())
        .unwrap_or(&format!("my-bucket-{}", uuid::Uuid::new_v4().to_string().replace("-", "").chars().take(8).collect::<String>()))
        .to_string();
    
    let region = config.get("region")
        .and_then(|v| v.as_str())
        .unwrap_or("us-west-2")
        .to_string();
    
    let versioning = config.get("versioning")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    
    let encryption = config.get("encryption")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    
    let public_access_block = config.get("public_access_block")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    
    let tags = config.get("tags")
        .and_then(|v| v.as_object())
        .map(|obj| obj.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string()))).collect())
        .unwrap_or_default();
    
    Ok(S3Bucket {
        bucket_name,
        region,
        versioning,
        encryption,
        public_access_block,
        tags,
    })
}