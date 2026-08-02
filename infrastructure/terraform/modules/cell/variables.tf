variable "cell_id"          { type = string  description = "Short cell identifier, e.g. ke-1, eu-1 - matches cells.cell_id in Postgres." }
variable "region"           { type = string  description = "Region this cell serves - matches cells.region." }
variable "cluster_endpoint" { type = string }
variable "cluster_ca_cert"  { type = string }
variable "cluster_id"       { type = string }
variable "kubeconfig"       { type = string  default = "" }
variable "node_count"       { type = number  default = 3 }
variable "node_size"        { type = string }
variable "kubernetes_version" { type = string default = "1.29" }
variable "min_nodes"        { type = number  default = 2 }
variable "max_nodes"        { type = number  default = 10 }
variable "enable_autoscaling" { type = bool  default = true }
variable "enable_network_policy" { type = bool default = true }
