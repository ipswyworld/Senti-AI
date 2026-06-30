# infra/terraform/providers/hetzner/main.tf
# Hetzner Cloud deployment (cost-effective European option)

terraform {
  required_providers {
    hcloud = { source = "hetznercloud/hcloud" version = "~> 1.45" }
  }
}

provider "hcloud" {
  token = var.hcloud_token
}

resource "hcloud_network" "senti" {
  name     = "senti-network-${var.environment}"
  ip_range = "10.0.0.0/16"
}

resource "hcloud_network_subnet" "private" {
  network_id   = hcloud_network.senti.id
  type         = "cloud"
  network_zone = "eu-central"
  ip_range     = "10.0.1.0/24"
}

# K3s cluster on Hetzner (lightweight K8s for cost-efficiency)
resource "hcloud_server" "control_plane" {
  count       = 3
  name        = "senti-cp-${count.index}-${var.environment}"
  image       = "ubuntu-22.04"
  server_type = "cx31"    # 2 vCPU, 8GB RAM
  location    = var.hetzner_location
  ssh_keys    = [hcloud_ssh_key.senti.id]

  network {
    network_id = hcloud_network.senti.id
    ip         = "10.0.1.${10 + count.index}"
  }

  user_data = templatefile("${path.module}/cloud-init/k3s-server.yml", {
    k3s_token = var.k3s_token
    node_index = count.index
    vip        = "10.0.1.100"
  })

  labels = { role = "control-plane", project = "senti" }
}

resource "hcloud_server" "workers" {
  count       = var.worker_count
  name        = "senti-worker-${count.index}-${var.environment}"
  image       = "ubuntu-22.04"
  server_type = "cx51"    # 8 vCPU, 32GB RAM — for ML workers
  location    = var.hetzner_location
  ssh_keys    = [hcloud_ssh_key.senti.id]

  network {
    network_id = hcloud_network.senti.id
    ip         = "10.0.1.${20 + count.index}"
  }

  user_data = templatefile("${path.module}/cloud-init/k3s-agent.yml", {
    k3s_token  = var.k3s_token
    server_ip  = "10.0.1.10"
  })

  labels = { role = "worker", project = "senti" }
}

resource "hcloud_load_balancer" "senti" {
  name               = "senti-lb-${var.environment}"
  load_balancer_type = "lb11"
  location           = var.hetzner_location

  algorithm { type = "least_connections" }
}

resource "hcloud_ssh_key" "senti" {
  name       = "senti-key-${var.environment}"
  public_key = var.ssh_public_key
}
