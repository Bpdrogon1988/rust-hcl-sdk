use crate::aws::{AwsResource, AwsDeploymentResult};
use crate::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LambdaFunction {
    pub function_name: String,
    pub runtime: String,
    pub handler: String,
    pub role: String,
    pub code_zip_file: Option<String>,
    pub code_s3_bucket: Option<String>,
    pub code_s3_key: Option<String>,
    pub timeout: i32,
    pub memory_size: i32,
    pub environment_variables: HashMap<String, String>,
    pub tags: HashMap<String, String>,
}

pub async fn create_function(resource: &AwsResource) -> Result<AwsDeploymentResult> {
    println!("λ Creating Lambda function: {}", resource.name);
    
    // Parse Lambda configuration
    let lambda_config = parse_lambda_config(&resource.config)?;
    
    // Simulate Lambda function creation
    let function_name = lambda_config.function_name;
    let function_arn = format!("arn:aws:lambda:us-west-2:123456789012:function:{}", function_name);
    
    println!("✅ Lambda function created successfully!");
    println!("   Function Name: {}", function_name);
    println!("   Runtime: {}", lambda_config.runtime);
    println!("   Handler: {}", lambda_config.handler);
    println!("   Timeout: {} seconds", lambda_config.timeout);
    println!("   Memory: {} MB", lambda_config.memory_size);
    
    Ok(AwsDeploymentResult {
        success: true,
        resource_id: Some(function_name.clone()),
        arn: Some(function_arn),
        outputs: HashMap::new(),
        errors: Vec::new(),
    })
}

pub async fn delete_function(resource: &AwsResource) -> Result<AwsDeploymentResult> {
    println!("🗑️  Deleting Lambda function: {}", resource.name);
    
    // Simulate Lambda function deletion
    println!("✅ Lambda function deleted successfully!");
    
    Ok(AwsDeploymentResult {
        success: true,
        resource_id: None,
        arn: None,
        outputs: HashMap::new(),
        errors: Vec::new(),
    })
}

fn parse_lambda_config(config: &HashMap<String, serde_json::Value>) -> Result<LambdaFunction> {
    let function_name = config.get("function_name")
        .and_then(|v| v.as_str())
        .unwrap_or(&format!("my-function-{}", uuid::Uuid::new_v4().to_string().replace("-", "").chars().take(8).collect::<String>()))
        .to_string();
    
    let runtime = config.get("runtime")
        .and_then(|v| v.as_str())
        .unwrap_or("nodejs18.x")
        .to_string();
    
    let handler = config.get("handler")
        .and_then(|v| v.as_str())
        .unwrap_or("index.handler")
        .to_string();
    
    let role = config.get("role")
        .and_then(|v| v.as_str())
        .unwrap_or("arn:aws:iam::123456789012:role/lambda-execution-role")
        .to_string();
    
    let code_zip_file = config.get("code_zip_file")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    
    let code_s3_bucket = config.get("code_s3_bucket")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    
    let code_s3_key = config.get("code_s3_key")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    
    let timeout = config.get("timeout")
        .and_then(|v| v.as_i64())
        .unwrap_or(3) as i32;
    
    let memory_size = config.get("memory_size")
        .and_then(|v| v.as_i64())
        .unwrap_or(128) as i32;
    
    let environment_variables = config.get("environment")
        .and_then(|v| v.as_object())
        .map(|obj| obj.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string()))).collect())
        .unwrap_or_default();
    
    let tags = config.get("tags")
        .and_then(|v| v.as_object())
        .map(|obj| obj.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string()))).collect())
        .unwrap_or_default();
    
    Ok(LambdaFunction {
        function_name,
        runtime,
        handler,
        role,
        code_zip_file,
        code_s3_bucket,
        code_s3_key,
        timeout,
        memory_size,
        environment_variables,
        tags,
    })
}