# infrastructure/terraform/modules/cell/main.tf
#
# Cell architecture (task #356): blast-radius isolation for a
# billions-of-users target. Right now there is one shared control plane
# and one namespace (infrastructure/kubernetes/namespace.yaml) - a bug or
# an overload in one code path can affect every tenant at once. A "cell"
# is an independent slice: its own namespace (this module), its own
# resource quota and default-deny network policies (both already real in
# ../kubernetes - not duplicated here), serving a bounded set of tenants
# (tracked in Postgres via the `cells` + `tenant_shard_map` tables,
# core/api/src/db/cell_registry.rs).
#
# This module is deliberately a THIN wrapper, not a new resource type -
# ../kubernetes already takes `namespace` as a parameter and already
# applies quota + default-deny ingress/egress per-namespace. A cell is
# exactly one more invocation of that module with a cell-scoped
# namespace, called once per cell instead of hand-building namespace
# names inline every time. Real multi-cell composition (the concrete
# reason this module exists) looks like:
#
#   module "cell_ke_1" {
#     source           = "../modules/cell"
#     cell_id          = "ke-1"
#     region           = "africa-south1"
#     cluster_endpoint = module.gke_ke.endpoint
#     cluster_ca_cert  = module.gke_ke.ca_certificate
#     cluster_id       = module.gke_ke.cluster_id
#     node_size        = "e2-standard-4"
#   }
#
#   module "cell_eu_1" {
#     source           = "../modules/cell"
#     cell_id          = "eu-1"
#     region           = "europe-west1"
#     cluster_endpoint = module.gke_eu.endpoint
#     cluster_ca_cert  = module.gke_eu.ca_certificate
#     cluster_id       = module.gke_eu.cluster_id
#     node_size        = "e2-standard-4"
#   }
#
# Each cell can live on its own cluster (full physical isolation, the
# real target for a data-residency-driven cell like eu-1) or share a
# cluster via a distinct namespace (cheaper, still gets quota + network
# isolation) - this module doesn't force either; it takes whatever
# cluster connection details the caller passes, same contract as
# ../kubernetes itself.

module "namespace" {
  source = "../kubernetes"

  cluster_name       = "senti-cell-${var.cell_id}"
  namespace          = "senti-cell-${var.cell_id}"
  region             = var.region
  cluster_endpoint   = var.cluster_endpoint
  cluster_ca_cert    = var.cluster_ca_cert
  cluster_id         = var.cluster_id
  kubeconfig         = var.kubeconfig
  node_count         = var.node_count
  node_size          = var.node_size
  kubernetes_version = var.kubernetes_version
  min_nodes          = var.min_nodes
  max_nodes          = var.max_nodes
  enable_autoscaling = var.enable_autoscaling
  enable_network_policy = var.enable_network_policy
  tags = {
    "senti-cell-id" = var.cell_id
    "senti-region"  = var.region
  }
}
