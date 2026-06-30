# infra/terraform/providers/azure/main.tf
# Azure AKS deployment

terraform {
  required_providers {
    azurerm = { source = "hashicorp/azurerm" version = "~> 3.0" }
  }
}

provider "azurerm" {
  features {}
  subscription_id = var.subscription_id
}

resource "azurerm_resource_group" "senti" {
  name     = "rg-senti-${var.environment}"
  location = var.azure_region
  tags     = { Project = "senti", Environment = var.environment }
}

resource "azurerm_virtual_network" "senti" {
  name                = "vnet-senti-${var.environment}"
  address_space       = ["10.0.0.0/16"]
  location            = azurerm_resource_group.senti.location
  resource_group_name = azurerm_resource_group.senti.name
}

resource "azurerm_subnet" "aks" {
  name                 = "subnet-aks"
  resource_group_name  = azurerm_resource_group.senti.name
  virtual_network_name = azurerm_virtual_network.senti.name
  address_prefixes     = ["10.0.1.0/24"]
}

resource "azurerm_subnet" "db" {
  name                 = "subnet-db"
  resource_group_name  = azurerm_resource_group.senti.name
  virtual_network_name = azurerm_virtual_network.senti.name
  address_prefixes     = ["10.0.2.0/24"]
  service_endpoints    = ["Microsoft.Sql"]
  delegation {
    name = "fs"
    service_delegation {
      name    = "Microsoft.DBforPostgreSQL/flexibleServers"
      actions = ["Microsoft.Network/virtualNetworks/subnets/join/action"]
    }
  }
}

resource "azurerm_kubernetes_cluster" "senti" {
  name                = "aks-senti-${var.environment}"
  location            = azurerm_resource_group.senti.location
  resource_group_name = azurerm_resource_group.senti.name
  dns_prefix          = "senti-${var.environment}"
  kubernetes_version  = "1.29"

  default_node_pool {
    name                = "critical"
    node_count          = 3
    vm_size             = "Standard_D2s_v3"
    enable_auto_scaling = true
    min_count           = 2
    max_count           = 6
    vnet_subnet_id      = azurerm_subnet.aks.id
    node_labels         = { tier = "critical" }
  }

  identity { type = "SystemAssigned" }

  network_profile {
    network_plugin = "azure"
    network_policy = "calico"
    service_cidr   = "10.1.0.0/16"
    dns_service_ip = "10.1.0.10"
  }

  tags = { Project = "senti", Environment = var.environment }
}

resource "azurerm_kubernetes_cluster_node_pool" "workers" {
  name                  = "workers"
  kubernetes_cluster_id = azurerm_kubernetes_cluster.senti.id
  vm_size               = "Standard_D4s_v3"
  node_count            = 2
  enable_auto_scaling   = true
  min_count             = 1
  max_count             = 8
  node_labels           = { tier = "worker" }
}

# Azure PostgreSQL Flexible Server
resource "azurerm_postgresql_flexible_server" "senti" {
  name                   = "psql-senti-${var.environment}"
  resource_group_name    = azurerm_resource_group.senti.name
  location               = azurerm_resource_group.senti.location
  version                = "16"
  delegated_subnet_id    = azurerm_subnet.db.id
  administrator_login    = "senti_admin"
  administrator_password = var.db_password
  zone                   = "1"
  backup_retention_days  = 7
  geo_redundant_backup_enabled = true
  storage_mb             = 65536
  sku_name               = "GP_Standard_D2s_v3"
  tags = { Project = "senti", Environment = var.environment }
}

# Azure Cache for Redis
resource "azurerm_redis_cache" "senti" {
  name                = "redis-senti-${var.environment}"
  location            = azurerm_resource_group.senti.location
  resource_group_name = azurerm_resource_group.senti.name
  capacity            = 2
  family              = "C"
  sku_name            = "Standard"
  enable_non_ssl_port = false
  minimum_tls_version = "1.2"
  redis_configuration {
    enable_authentication = true
    maxmemory_policy      = "allkeys-lru"
  }
  tags = { Project = "senti", Environment = var.environment }
}

# Azure Key Vault
resource "azurerm_key_vault" "senti" {
  name                        = "kv-senti-${var.environment}"
  location                    = azurerm_resource_group.senti.location
  resource_group_name         = azurerm_resource_group.senti.name
  enabled_for_disk_encryption = true
  tenant_id                   = var.tenant_id
  sku_name                    = "standard"
  purge_protection_enabled    = true
}
