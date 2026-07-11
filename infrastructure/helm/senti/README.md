# Senti Helm Chart

Open Items #6 / Layer 9 #129. Templates the control-plane Deployment/Service, HPA, and the Jaeger tracing deployment (`infrastructure/kubernetes/tracing.yaml`'s templated equivalent).

## Scope boundary (honest, not an oversight)

The GKE-specific Ingress/BackendConfig/ManagedCertificate (`infrastructure/kubernetes/gke-ingress.yaml`, real Cloud Armor + CDN + managed HTTPS) and the Istio mTLS policies (`infrastructure/istio/*.yaml`) are **not yet templated into this chart** — they stay as raw manifests applied alongside it (`kubectl apply -f infrastructure/kubernetes/gke-ingress.yaml -f infrastructure/istio/`). Both are cloud/mesh-specific CRDs that only make sense on a GKE cluster with Istio already installed; folding them into this chart's default `helm install` path would make the chart fail on every non-GKE target. A `senti-gke` subchart or `gke.enabled` conditional block covering them is the natural next step once a second (GKE) environment is actually being stood up.

## Install

```bash
helm install senti infrastructure/helm/senti -n senti --create-namespace
```

## Values

See `values.yaml` for the full set — `controlPlane.image.repository`, `autoscaling.min/maxReplicas`, `dataResidency.region` (Layer 9 #113), and `tracing.enabled` are the ones most deployments will want to override.
