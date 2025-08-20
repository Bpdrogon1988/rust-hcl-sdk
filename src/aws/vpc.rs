use crate::aws::{AwsResource, AwsDeploymentResult};
use crate::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vpc {
    pub cidr_block: String,
    pub enable_dns_hostnames: bool,
    pub enable_dns_support: bool,
    pub instance_tenancy: String,
    pub subnets: Vec<Subnet>,
    pub internet_gateway: bool,
    pub nat_gateway: bool,
    pub tags: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subnet {
    pub cidr_block: String,
    pub availability_zone: String,
    pub map_public_ip_on_launch: bool,
    pub tags: HashMap<String, String>,
}

pub async fn create_vpc(resource: &AwsResource) -> Result<AwsDeploymentResult> {
    println!("🌐 Creating VPC: {}", resource.name);
    
    // Parse VPC configuration
    let vpc_config = parse_vpc_config(&resource.config)?;
    
    // Simulate VPC creation
    let vpc_id = format!("vpc-{}", uuid::Uuid::new_v4().to_string().replace("-", "").chars().take(8).collect::<String>());
    let vpc_arn = format!("arn:aws:ec2:us-west-2:123456789012:vpc/{}", vpc_id);
    
    println!("✅ VPC created successfully!");
    println!("   VPC ID: {}", vpc_id);
    println!("   CIDR Block: {}", vpc_config.cidr_block);
    println!("   DNS Hostnames: {}", vpc_config.enable_dns_hostnames);
    println!("   DNS Support: {}", vpc_config.enable_dns_support);
    println!("   Subnets: {}", vpc_config.subnets.len());
    
    let mut outputs = HashMap::new();
    outputs.insert("vpc_id".to_string(), vpc_id.clone());
    outputs.insert("vpc_arn".to_string(), vpc_arn.clone());
    
    Ok(AwsDeploymentResult {
        success: true,
        resource_id: Some(vpc_id),
        arn: Some(vpc_arn),
        outputs,
        errors: Vec::new(),
    })
}

pub async fn delete_vpc(resource: &AwsResource) -> Result<AwsDeploymentResult> {
    println!("🗑️  Deleting VPC: {}", resource.name);
    
    // Simulate VPC deletion
    println!("✅ VPC deleted successfully!");
    
    Ok(AwsDeploymentResult {
        success: true,
        resource_id: None,
        arn: None,
        outputs: HashMap::new(),
        errors: Vec::new(),
    })
}

fn parse_vpc_config(config: &HashMap<String, serde_json::Value>) -> Result<Vpc> {
    let cidr_block = config.get("cidr_block")
        .and_then(|v| v.as_str())
        .unwrap_or("10.0.0.0/16")
        .to_string();
    
    let enable_dns_hostnames = config.get("enable_dns_hostnames")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    
    let enable_dns_support = config.get("enable_dns_support")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    
    let instance_tenancy = config.get("instance_tenancy")
        .and_then(|v| v.as_str())
        .unwrap_or("default")
        .to_string();
    
    let internet_gateway = config.get("internet_gateway")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    
    let nat_gateway = config.get("nat_gateway")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    
    let subnets = config.get("subnets")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(|v| parse_subnet_config(v)).collect())
        .unwrap_or_default();
    
    let tags = config.get("tags")
        .and_then(|v| v.as_object())
        .map(|obj| obj.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string()))).collect())
        .unwrap_or_default();
    
    Ok(Vpc {
        cidr_block,
        enable_dns_hostnames,
        enable_dns_support,
        instance_tenancy,
        subnets,
        internet_gateway,
        nat_gateway,
        tags,
    })
}

fn parse_subnet_config(value: &serde_json::Value) -> Option<Subnet> {
    let obj = value.as_object()?;
    
    let cidr_block = obj.get("cidr_block")?
        .as_str()?
        .to_string();
    
    let availability_zone = obj.get("availability_zone")?
        .as_str()?
        .to_string();
    
    let map_public_ip_on_launch = obj.get("map_public_ip_on_launch")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    
    let tags = obj.get("tags")
        .and_then(|v| v.as_object())
        .map(|obj| obj.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string()))).collect())
        .unwrap_or_default();
    
    Some(Subnet {
        cidr_block,
        availability_zone,
        map_public_ip_on_launch,
        tags,
    })
}