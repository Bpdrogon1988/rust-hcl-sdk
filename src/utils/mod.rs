use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub fn read_config_file(path: &str) -> crate::Result<HashMap<String, serde_json::Value>> {
    if !Path::new(path).exists() {
        return Ok(HashMap::new());
    }
    
    let content = fs::read_to_string(path)?;
    let config: HashMap<String, serde_json::Value> = serde_json::from_str(&content)?;
    Ok(config)
}

pub fn write_config_file(path: &str, config: &HashMap<String, serde_json::Value>) -> crate::Result<()> {
    let content = serde_json::to_string_pretty(config)?;
    fs::write(path, content)?;
    Ok(())
}

pub fn ensure_directory_exists(path: &str) -> crate::Result<()> {
    if !Path::new(path).exists() {
        fs::create_dir_all(path)?;
    }
    Ok(())
}

pub fn get_file_extension(path: &str) -> Option<String> {
    Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|s| s.to_lowercase())
}
