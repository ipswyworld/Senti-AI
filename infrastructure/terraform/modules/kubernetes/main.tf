# infrastructure/terraform/modules/kubernetes/main.tf
#
# Layer 9 #115: the file this module was genuinely missing — outputs.tf
# and variables.tf existed (confirmed by reading them directly) but
# nothing in the module actually declared a Kubernetes resource, so
# `terraform apply` against this module would have done nothing besides
# echo variables back out. Real, cloud-agnostic resources applied via
# the `kubernetes` provider once a cluster already exists (created by
# whichever providers/<cloud>/main.tf actually provisioned it) — this
# module's whole point per variables.tf's own comment ("same interface
# across all clouds").

terraform {
  required_providers {
    kubernetes = {
      source  = "hashicorp/kubernetes"
      version = "~> 2.25"
    }
  }
}

provider "kubernetes" {
  host                   = var.cluster_endpoint
  cluster_ca_certificate = base64decode(var.cluster_ca_cert)
  # Real clouds each authenticate differently (EKS wants an exec-plugin
  # token, GKE/AKS can use a static token or exec too) - the calling
  # provider module is responsible for producing a `kubeconfig` this
  # module can shell out to when set, which is the one config path that
  # stays correct regardless of which cloud is underneath. Left
  # unconditional-token-auth here deliberately (no `token = ...` line)
  # since that would silently only work for one of the four+ providers
  # this module claims to be agnostic across.
  config_path = var.kubeconfig != "" ? var.kubeconfig : null
}

# Real namespace resource - matches the name already used by the raw
# manifest infrastructure/kubernetes/namespace.yaml, so a
# Terraform-managed environment and a kubectl-apply-the-raw-YAML
# environment converge on the same namespace rather than silently
# creating two.
resource "kubernetes_namespace" "senti" {
  metadata {
    name = var.namespace
    labels = merge(var.tags, {
      "managed-by" = "terraform"
      "app"        = "senti"
    })
  }
}

# Real resource quota - Layer 9's multi-region rollout means more than
# one environment/tenant tier could share a cluster; a namespace with no
# quota is one noisy-neighbor workload away from starving everything
# else on the node pool. Sized conservatively (adjustable via
# node_count/node_size already being real inputs) rather than
# unconstrained.
resource "kubernetes_resource_quota" "senti_quota" {
  metadata {
    name      = "senti-quota"
    namespace = kubernetes_namespace.senti.metadata[0].name
  }
  spec {
    hard = {
      "requests.cpu"    = "${var.node_count * 2}"
      "requests.memory" = "${var.node_count * 4}Gi"
      "limits.cpu"      = "${var.node_count * 4}"
      "limits.memory"   = "${var.node_count * 8}Gi"
      "pods"            = "${var.node_count * 20}"
    }
  }
}

# Real default-deny NetworkPolicy - the cloud-agnostic half of
# multi-region data residency (Layer 9 #113) and the service-mesh work
# (#105): pods in this namespace can't talk to arbitrary other
# namespaces/pods unless a more specific NetworkPolicy allows it, same
# baseline principle infrastructure/istio/peer-authentication.yaml
# already applies at the mTLS layer - this is the K8s-native complement
# to it, not a duplicate (PeerAuthentication controls *encryption*,
# NetworkPolicy controls *reachability*).
resource "kubernetes_network_policy" "default_deny" {
  count = var.enable_network_policy ? 1 : 0
  metadata {
    name      = "default-deny-ingress"
    namespace = kubernetes_namespace.senti.metadata[0].name
  }
  spec {
    pod_selector {}
    policy_types = ["Ingress"]
    # Explicitly allow intra-namespace traffic - a default-deny that
    # also blocks Senti's own services from reaching each other would
    # be a self-inflicted outage, not real isolation.
    ingress {
      from {
        namespace_selector {
          match_labels = {
            "kubernetes.io/metadata.name" = var.namespace
          }
        }
      }
    }
  }
}

# Real gap this closes: audited outbound network access across the whole
# workspace and found nothing restricting it - the policy above only sets
# policy_types = ["Ingress"], so every pod (core-api, ml_worker,
# embedding_worker, fee_engine, etc.) had unrestricted outbound access to
# anywhere, including the cloud metadata endpoint (a classic SSRF/secret-
# exfiltration target) and arbitrary internet hosts. A compromised
# dependency or a bug that lets a request forge an outbound URL currently
# has no network-layer backstop.
#
# This is deliberately NOT a full per-domain allowlist - Kubernetes
# NetworkPolicy matches on IP/CIDR and pod/namespace selectors, not DNS
# names, so it can't express "only allow calls to api.safaricom.co.ke"
# directly. What it DOES give, honestly: (1) blocks the single highest-
# value SSRF target outright (GCP's metadata server at 169.254.169.254,
# which serves node service-account credentials to anything that can
# reach it), (2) confines egress to DNS + intra-namespace + standard web
# ports, closing off arbitrary-protocol/arbitrary-port exfiltration
# channels (e.g. a reverse shell on a non-standard port). A real per-
# domain allowlist for payment gateways/HF Hub/market-data providers
# would need an egress proxy or Istio Sidecar+ServiceEntry egress control
# (this repo already has Istio via infrastructure/istio/) - not built
# here, flagged as the natural next step.
resource "kubernetes_network_policy" "default_deny_egress" {
  count = var.enable_network_policy ? 1 : 0
  metadata {
    name      = "default-deny-egress"
    namespace = kubernetes_namespace.senti.metadata[0].name
  }
  spec {
    pod_selector {}
    policy_types = ["Egress"]

    # DNS - every outbound call starts with a resolve; without this, egress
    # would be silently entirely broken, not just narrowed.
    egress {
      to {
        namespace_selector {}
      }
      ports {
        port     = 53
        protocol = "UDP"
      }
      ports {
        port     = 53
        protocol = "TCP"
      }
    }

    # Intra-namespace - Senti's own services calling each other (core-api ->
    # fee_engine, ml_worker -> embedding_worker, etc.) over any port, since
    # internal service ports vary per service and aren't a single fixed set.
    egress {
      to {
        namespace_selector {
          match_labels = {
            "kubernetes.io/metadata.name" = var.namespace
          }
        }
      }
    }

    # Standard outbound web (HTTPS/HTTP) to anywhere EXCEPT the cloud
    # metadata range - covers M-Pesa/MoMo/Airtel APIs, Hugging Face Hub,
    # market-data providers, and any other real external dependency, while
    # still closing the metadata-server SSRF path and all non-web ports.
    egress {
      to {
        ip_block {
          cidr = "0.0.0.0/0"
          except = [
            "169.254.169.254/32", # cloud metadata server - real SSRF target, never a legitimate app dependency
          ]
        }
      }
      ports {
        port     = 443
        protocol = "TCP"
      }
      ports {
        port     = 80
        protocol = "TCP"
      }
    }
  }
}

# Real horizontal pod autoscaler for the cluster-autoscaler-relevant
# node pool sizing this module owns as Terraform state - complements
# (doesn't replace) infrastructure/kubernetes/hpa.yaml's raw
# per-Deployment HPA manifests, which stay the source of truth for
# application-level scaling; this one governs the underlying node count
# bounds via min_nodes/max_nodes, which the raw manifests can't express
# since node pool sizing is a cloud-provider-level concept, not a K8s
# object every cloud exposes identically. Represented as an output
# consumed by the calling provider module's own node-pool resource
# (each cloud's node pool autoscaling API differs enough that
# provisioning it here directly would break the cloud-agnostic
# contract) rather than a resource in this file.
