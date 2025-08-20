# 🦀 Rust HCL SDK

A Rust SDK for HashiCorp Configuration Language (HCL) with command-line deployment capabilities.

## 🚀 Features

- **🔍 HCL Parsing & Validation** - Parse and validate HCL configurations
- **🚀 Multi-Provider Deployment** - Deploy to AWS, Azure, GCP, Kubernetes
- **📋 Deployment Planning** - Preview changes before deployment
- **🔄 Format Conversion** - Convert between HCL, JSON, YAML, TOML
- **🛡️ Safety Features** - Dry-run mode, confirmation prompts
- **📊 Progress Tracking** - Real-time deployment progress
- **🔧 Extensible Architecture** - Easy to add new providers
- **📝 Comprehensive Logging** - Detailed deployment logs

## 📦 Installation

```bash
# Clone the repository
git clone <repository-url>
cd rust-hcl-sdk

# Build the project
cargo build --release

# Install globally (optional)
cargo install --path .
```

## 🛠️ Usage

### Basic Commands

```bash
# Parse and validate HCL file
hcl-deploy parse --file infrastructure.hcl

# Plan deployment
hcl-deploy plan --file infrastructure.hcl --provider aws

# Deploy with confirmation
hcl-deploy deploy --file infrastructure.hcl --provider aws

# Deploy without confirmation
hcl-deploy deploy --file infrastructure.hcl --provider aws --auto-approve

# Dry run deployment
hcl-deploy deploy --file infrastructure.hcl --provider aws --dry-run

# Destroy resources
hcl-deploy destroy --file infrastructure.hcl --provider aws --auto-approve

# Validate configuration
hcl-deploy validate --file infrastructure.hcl

# Convert between formats
hcl-deploy convert --input infrastructure.hcl --output infrastructure.json --format json
```

### Example HCL Configuration

```hcl
# infrastructure.hcl
variable.region = "us-west-2"
variable.instance_type = "t3.micro"

# JSON format also supported
{
  "variable": {
    "region": {"default": "us-west-2"},
    "instance_type": {"default": "t3.micro"}
  },
  "resource": {
    "aws_instance": {
      "web": {
        "ami": "ami-12345678",
        "instance_type": "var.instance_type"
      }
    }
  }
}
```

## 🏗️ Architecture

```
rust-hcl-sdk/
├── src/
│   ├── main.rs                 # CLI entry point
│   ├── lib.rs                  # Library entry point
│   ├── cli/                    # Command-line interface
│   ├── hcl/                    # HCL parsing and validation
│   ├── deploy/                 # Deployment logic
│   ├── providers/              # Cloud provider implementations
│   └── utils/                  # Utility functions
```

## 🔧 Development

### Prerequisites

- Rust 1.70+ 
- Cargo

### Building

```bash
# Development build
cargo build

# Release build
cargo build --release

# Run tests
cargo test

# Check code
cargo check
```

### Adding New Providers

1. Implement the `Provider` trait in `src/providers/`
2. Add provider-specific logic
3. Update the deployer to handle the new provider

## 📋 TODO

- [ ] Implement full HCL parsing (currently using basic key-value parsing)
- [ ] Add more cloud providers (AWS, Azure, GCP)
- [ ] Implement Kubernetes deployment
- [ ] Add Terraform integration
- [ ] Add configuration validation
- [ ] Add deployment rollback functionality
- [ ] Add monitoring and metrics
- [ ] Add comprehensive tests

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Submit a pull request

## 📄 License

MIT License - see LICENSE file for details

## 🆘 Support

For issues and questions, please open an issue on GitHub.
