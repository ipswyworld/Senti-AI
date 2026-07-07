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
