# infra/terraform/providers/oracle/main.tf
# Oracle Cloud Infrastructure (OCI) deployment
# Free tier eligible resources marked with comment

terraform {
  required_providers {
    oci = { source = "oracle/oci" version = "~> 5.0" }
  }
}

provider "oci" {
  tenancy_ocid     = var.tenancy_ocid
  user_ocid        = var.user_ocid
  fingerprint      = var.fingerprint
  private_key_path = var.private_key_path
  region           = var.oci_region
}

# VCN (Virtual Cloud Network)
resource "oci_core_vcn" "senti" {
  compartment_id = var.compartment_id
  cidr_block     = "10.0.0.0/16"
  display_name   = "senti-vcn-${var.environment}"
  dns_label      = "senti"
}

resource "oci_core_subnet" "private" {
  compartment_id    = var.compartment_id
  vcn_id            = oci_core_vcn.senti.id
  cidr_block        = "10.0.1.0/24"
  display_name      = "senti-private"
  prohibit_public_ip_on_vnic = true
  dns_label         = "private"
}

resource "oci_core_subnet" "public" {
  compartment_id = var.compartment_id
  vcn_id         = oci_core_vcn.senti.id
  cidr_block     = "10.0.2.0/24"
  display_name   = "senti-public"
  dns_label      = "public"
}

# OKE (Oracle Container Engine for Kubernetes)
resource "oci_containerengine_cluster" "senti" {
  compartment_id     = var.compartment_id
  kubernetes_version = "v1.29.1"
  name               = "senti-${var.environment}"
  vcn_id             = oci_core_vcn.senti.id

  endpoint_config {
    is_public_ip_enabled = false
    subnet_id            = oci_core_subnet.private.id
  }

  options {
    add_ons {
      is_kubernetes_dashboard_enabled = false
      is_tiller_enabled               = false
    }
    kubernetes_network_config {
      pods_cidr     = "10.244.0.0/16"
      services_cidr = "10.96.0.0/16"
    }
  }
}

resource "oci_containerengine_node_pool" "critical" {
  cluster_id         = oci_containerengine_cluster.senti.id
  compartment_id     = var.compartment_id
  kubernetes_version = "v1.29.1"
  name               = "critical"
  node_shape         = "VM.Standard.E4.Flex"    # FREE: VM.Standard.A1.Flex (Ampere)

  node_shape_config {
    memory_in_gbs = 16
    ocpus         = 2
  }

  node_config_details {
    size = 3
    placement_configs {
      availability_domain = var.availability_domain
      subnet_id           = oci_core_subnet.private.id
      fault_domains       = ["FAULT-DOMAIN-1", "FAULT-DOMAIN-2"]
    }
  }
}

# Autonomous Database (PostgreSQL-compatible)
resource "oci_database_autonomous_database" "senti" {
  compartment_id           = var.compartment_id
  db_name                  = "sentidb"
  display_name             = "Senti Database ${var.environment}"
  db_workload              = "OLTP"
  cpu_core_count           = 2         # FREE: 1 OCPU on Always Free tier
  data_storage_size_in_tbs = 1
  is_free_tier             = var.use_free_tier   # true for Oracle Always Free
  admin_password           = var.db_password
  is_auto_scaling_enabled  = true
  whitelisted_ips          = [oci_core_subnet.private.id]
}
