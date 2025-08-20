# AWS Resources Sample Configuration
# Demonstrates all 6 core AWS services

# Variables
variable.region = "us-west-2"
variable.environment = "production"

# VPC Configuration
resource.aws_vpc.main = {
  cidr_block = "10.0.0.0/16"
  enable_dns_hostnames = true
  enable_dns_support = true
  instance_tenancy = "default"
  internet_gateway = true
  nat_gateway = true
  tags = {
    Name = "main-vpc"
    Environment = "production"
  }
}

# IAM Role for Lambda
resource.aws_iam_role.lambda_execution = {
  name = "lambda-execution-role"
  assume_role_policy = "{\"Version\":\"2012-10-17\",\"Statement\":[{\"Effect\":\"Allow\",\"Principal\":{\"Service\":\"lambda.amazonaws.com\"},\"Action\":\"sts:AssumeRole\"}]}"
  description = "Execution role for Lambda functions"
  path = "/"
  managed_policy_arns = [
    "arn:aws:iam::aws:policy/service-role/AWSLambdaBasicExecutionRole"
  ]
  tags = {
    Name = "lambda-execution-role"
    Service = "lambda"
  }
}

# S3 Bucket for application data
resource.aws_s3_bucket.app_data = {
  bucket = "my-app-data-bucket"
  region = "us-west-2"
  versioning = true
  encryption = true
  public_access_block = true
  tags = {
    Name = "app-data-bucket"
    Purpose = "application-storage"
  }
}

# RDS Database Instance
resource.aws_db_instance.app_database = {
  engine = "mysql"
  instance_class = "db.t3.micro"
  allocated_storage = 20
  db_name = "myappdb"
  username = "admin"
  password = "securepassword123"
  vpc_security_group_ids = ["sg-12345678"]
  db_subnet_group_name = "default"
  backup_retention_period = 7
  multi_az = false
  tags = {
    Name = "app-database"
    Environment = "production"
  }
}

# Lambda Function
resource.aws_lambda_function.api_handler = {
  function_name = "api-handler"
  runtime = "nodejs18.x"
  handler = "index.handler"
  role = "arn:aws:iam::123456789012:role/lambda-execution-role"
  timeout = 30
  memory_size = 256
  environment = {
    NODE_ENV = "production"
    DB_HOST = "myappdb.123456789012.us-west-2.rds.amazonaws.com"
  }
  tags = {
    Name = "api-handler"
    Service = "api"
  }
}

# EC2 Instance
resource.aws_instance.web_server = {
  instance_type = "t3.micro"
  ami = "ami-12345678"
  key_name = "my-key-pair"
  security_groups = ["sg-87654321"]
  subnet_id = "subnet-12345678"
  user_data = "#!/bin/bash\nyum update -y\nyum install -y httpd\nsystemctl start httpd\nsystemctl enable httpd"
  tags = {
    Name = "web-server"
    Role = "web"
  }
}