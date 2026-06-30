# infra/terraform/modules/kubernetes/outputs.tf

output "cluster_endpoint"       { value = var.cluster_endpoint }
output "cluster_ca_certificate" { value = var.cluster_ca_cert }
output "kubeconfig"             { value = var.kubeconfig }
output "cluster_id"             { value = var.cluster_id }
