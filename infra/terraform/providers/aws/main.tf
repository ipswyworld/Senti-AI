# infra/terraform/providers/aws/main.tf
# AWS EKS deployment

terraform {
  required_providers {
    aws = { source = "hashicorp/aws" version = "~> 5.0" }
  }
}

provider "aws" {
  region = var.aws_region
}

# VPC
module "vpc" {
  source  = "terraform-aws-modules/vpc/aws"
  version = "~> 5.0"
  name    = "senti-vpc"
  cidr    = "10.0.0.0/16"
  azs     = ["${var.aws_region}a", "${var.aws_region}b", "${var.aws_region}c"]
  private_subnets = ["10.0.1.0/24", "10.0.2.0/24", "10.0.3.0/24"]
  public_subnets  = ["10.0.101.0/24", "10.0.102.0/24", "10.0.103.0/24"]
  enable_nat_gateway = true
  single_nat_gateway = false  # HA NAT
  tags = { Project = "senti", Environment = var.environment }
}

# EKS Cluster
module "eks" {
  source  = "terraform-aws-modules/eks/aws"
  version = "~> 20.0"

  cluster_name    = "senti-${var.environment}"
  cluster_version = "1.29"
  vpc_id          = module.vpc.vpc_id
  subnet_ids      = module.vpc.private_subnets

  eks_managed_node_groups = {
    critical = {
      name           = "senti-critical"
      instance_types = ["t3.large"]
      min_size       = 2
      max_size       = 6
      desired_size   = 3
      labels         = { tier = "critical" }
    }
    workers = {
      name           = "senti-workers"
      instance_types = ["t3.xlarge"]
      min_size       = 1
      max_size       = 8
      desired_size   = 2
      labels         = { tier = "worker" }
    }
    gpu = {
      name           = "senti-gpu"
      instance_types = ["g4dn.xlarge"]
      min_size       = 0
      max_size       = 2
      desired_size   = 0   # Scale to 0 when not needed
      labels         = { tier = "gpu", workload = "ml" }
      taints         = [{ key = "nvidia.com/gpu", value = "true", effect = "NO_SCHEDULE" }]
    }
  }

  tags = { Project = "senti", Environment = var.environment }
}

# RDS PostgreSQL (private, no public access)
resource "aws_db_instance" "postgres" {
  identifier        = "senti-postgres-${var.environment}"
  engine            = "postgres"
  engine_version    = "16"
  instance_class    = "db.t3.medium"
  allocated_storage = 100
  storage_encrypted = true
  kms_key_id        = aws_kms_key.senti.arn

  db_name  = "senti_v2"
  username = "senti_admin"
  password = var.db_password

  vpc_security_group_ids = [aws_security_group.postgres.id]
  db_subnet_group_name   = aws_db_subnet_group.senti.name
  publicly_accessible    = false

  backup_retention_period = 7
  backup_window           = "03:00-04:00"
  maintenance_window      = "sun:04:00-sun:05:00"
  deletion_protection     = true
  skip_final_snapshot     = false
  final_snapshot_identifier = "senti-final-${var.environment}"

  tags = { Project = "senti", Environment = var.environment }
}

# ElastiCache Redis
resource "aws_elasticache_replication_group" "redis" {
  replication_group_id = "senti-redis-${var.environment}"
  description          = "Senti Redis cache"
  node_type            = "cache.t3.medium"
  num_cache_clusters   = 2
  automatic_failover_enabled = true
  at_rest_encryption_enabled = true
  transit_encryption_enabled = true
  auth_token           = var.redis_auth_token
  subnet_group_name    = aws_elasticache_subnet_group.senti.name
  security_group_ids   = [aws_security_group.redis.id]
  tags = { Project = "senti", Environment = var.environment }
}

# KMS key for encryption
resource "aws_kms_key" "senti" {
  description             = "Senti encryption key"
  deletion_window_in_days = 30
  enable_key_rotation     = true
  tags = { Project = "senti" }
}

# Secrets Manager
resource "aws_secretsmanager_secret" "senti_secrets" {
  name       = "senti/${var.environment}/app"
  kms_key_id = aws_kms_key.senti.arn
}

# S3 for document storage
resource "aws_s3_bucket" "documents" {
  bucket = "senti-documents-${var.environment}-${var.aws_account_id}"
  tags   = { Project = "senti", Environment = var.environment }
}

resource "aws_s3_bucket_encryption" "documents" {
  bucket = aws_s3_bucket.documents.id
  rule {
    apply_server_side_encryption_by_default {
      sse_algorithm     = "aws:kms"
      kms_master_key_id = aws_kms_key.senti.arn
    }
  }
}

resource "aws_s3_bucket_public_access_block" "documents" {
  bucket                  = aws_s3_bucket.documents.id
  block_public_acls       = true
  block_public_policy     = true
  ignore_public_acls      = true
  restrict_public_buckets = true
}
