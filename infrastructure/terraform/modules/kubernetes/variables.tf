# infra/terraform/modules/kubernetes/variables.tf
# Provider-agnostic K8s module — same interface across all clouds

variable "cluster_name"       { type = string }
variable "node_count"         { type = number  default = 3 }
variable "node_size"          { type = string }
variable "kubernetes_version" { type = string  default = "1.29" }
variable "region"             { type = string }
variable "tags"               { type = map(string) default = {} }
variable "min_nodes"          { type = number  default = 2 }
variable "max_nodes"          { type = number  default = 10 }
variable "enable_autoscaling" { type = bool    default = true }

# Layer 9 #115: these four were referenced by outputs.tf but never
# declared here — a real bug that would fail `terraform validate`
# immediately (confirmed by reading both files directly before this
# fix). This module is a thin, cloud-agnostic layer over whatever
# provider module actually provisions the cluster (providers/aws,
# providers/gcp, etc., each with their own eks/gke/aks resource) — it
# takes that cluster's connection details as input and applies
# Kubernetes-level resources (main.tf, below) that don't depend on which
# cloud created the cluster.
variable "cluster_endpoint"   { type = string  description = "Cluster API server endpoint, from the provider-specific module that actually created the cluster." }
variable "cluster_ca_cert"    { type = string  description = "Base64 cluster CA certificate, from the provider-specific module." }
variable "kubeconfig"         { type = string  default = ""  description = "Rendered kubeconfig, if the calling provider module produces one (not every provider does)." }
variable "cluster_id"         { type = string  description = "Provider-specific cluster identifier (ARN/self_link/id depending on cloud)." }
variable "namespace"          { type = string  default = "senti"  description = "Namespace this module manages — matches infrastructure/kubernetes/namespace.yaml's raw manifest." }
variable "enable_network_policy" { type = bool default = true  description = "Whether to apply the default-deny NetworkPolicy below — real multi-region/multi-tenant isolation, not just a firewall rule left to each cloud's own defaults." }
