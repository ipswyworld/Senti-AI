# infra/terraform/providers/digitalocean/main.tf
# DigitalOcean deployment

terraform {
  required_providers {
    digitalocean = { source = "digitalocean/digitalocean" version = "~> 2.0" }
  }
}

provider "digitalocean" {
  token = var.do_token
}

resource "digitalocean_vpc" "senti" {
  name     = "senti-vpc-${var.environment}"
  region   = var.do_region
  ip_range = "10.0.0.0/16"
}

resource "digitalocean_kubernetes_cluster" "senti" {
  name     = "senti-${var.environment}"
  region   = var.do_region
  version  = "1.29.1-do.0"
  vpc_uuid = digitalocean_vpc.senti.id

  node_pool {
    name       = "critical"
    size       = "s-4vcpu-8gb"
    auto_scale = true
    min_nodes  = 2
    max_nodes  = 6
    node_count = 3
    labels     = { tier = "critical" }
  }

  tags = ["senti", var.environment]
}

resource "digitalocean_kubernetes_node_pool" "workers" {
  cluster_id = digitalocean_kubernetes_cluster.senti.id
  name       = "workers"
  size       = "s-8vcpu-16gb"
  auto_scale = true
  min_nodes  = 1
  max_nodes  = 8
  node_count = 2
  labels     = { tier = "worker" }
}

# Managed PostgreSQL
resource "digitalocean_database_cluster" "postgres" {
  name       = "senti-postgres-${var.environment}"
  engine     = "pg"
  version    = "16"
  size       = "db-s-2vcpu-4gb"
  region     = var.do_region
  node_count = 2    # HA with standby
  private_network_uuid = digitalocean_vpc.senti.id
  tags = ["senti", var.environment]
}

# Managed Redis
resource "digitalocean_database_cluster" "redis" {
  name       = "senti-redis-${var.environment}"
  engine     = "redis"
  version    = "7"
  size       = "db-s-1vcpu-2gb"
  region     = var.do_region
  node_count = 1
  private_network_uuid = digitalocean_vpc.senti.id
}

# Spaces (S3-compatible object storage)
resource "digitalocean_spaces_bucket" "documents" {
  name   = "senti-documents-${var.environment}"
  region = var.do_region
  acl    = "private"
  versioning { enabled = true }
}
