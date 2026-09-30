# Argo CD — Senti GitOps deployment

Closes the audit finding that `deploy.yml`/`release.yml` were 0-byte
placeholders implying deploy automation that didn't exist
(`SENTI_V2_MULTI_PERSONA_AUDIT_2026-08-06.md`, Part F4 / consolidated D#4).

## Model

- **Argo CD** (running in-cluster) is the only thing that ever applies
  manifests to Kubernetes. CI never runs `kubectl apply`.
- **CI's job** (`.github/workflows/deploy.yml`) is only to bump image tags
  in `infrastructure/kubernetes/overlays/{staging,production}/kustomization.yaml`
  and push that commit. Argo CD's controller detects the git change and
  reconciles.
- **Staging** (`senti-staging` Application) auto-syncs on every push to
  `master` that changes its overlay — always a live preview of what's about
  to ship.
- **Production** (`senti-production` Application) is sync-policy-manual.
  Promotion requires the GitHub `production` Environment's required
  reviewers (Settings → Environments → production → required reviewers),
  which is the actual approval gate. Once `ARGOCD_SERVER` /
  `ARGOCD_AUTH_TOKEN` repo secrets exist, `deploy.yml` also triggers the
  sync and rolls back automatically if the app doesn't reach `Healthy`
  within 5 minutes; until then, sync manually after approval:
  `argocd app sync senti-production`.

## One-time cluster bootstrap (not automated here — no live cluster to run this against)

```bash
kubectl create namespace argocd
kubectl apply -n argocd -f https://raw.githubusercontent.com/argoproj/argo-cd/stable/manifests/install.yaml

kubectl apply -f infrastructure/argocd/project.yaml
kubectl apply -f infrastructure/argocd/applications/senti-staging.yaml
kubectl apply -f infrastructure/argocd/applications/senti-production.yaml
```

Then, to let `deploy.yml`'s production job trigger syncs and rollbacks:

```bash
argocd account generate-token --account ci-deployer > token.txt
# store token.txt as the ARGOCD_AUTH_TOKEN repo secret, and the API
# server's URL as ARGOCD_SERVER
```

## Why Kustomize overlays, not two Helm charts or two branches

`infrastructure/kubernetes/*.yaml` (14 services' Deployments/Services +
shared config) predates this change and hardcodes `namespace: senti` on
every resource. Argo CD's per-Application `destination.namespace` does
**not** override a namespace a manifest already sets explicitly, so
pointing both a staging and a production Application at the same flat
directory would make staging also write into the production namespace.
`overlays/staging/` and `overlays/production/` retarget the namespace via
Kustomize's `namespace:` transformer (staging also drops replica counts to
1 per service) without touching the base manifests. Both overlays track
the same `master` branch — no separate long-lived environment branches to
keep in sync.

The existing `infrastructure/helm/senti/` chart is unrelated to this
(it only ever templated `control-plane`); it isn't part of either
Application here and can be retired or expanded later as a separate
decision.

## Deploying

- **Staging:** automatic — merge to `master`, `deploy-staging` bumps tags,
  Argo CD applies.
- **Production:** `gh workflow run deploy.yml -f environment=production`
  (or the Actions UI), approve the `production` Environment gate when
  prompted, then sync per the model above.

## What this does not yet do

- No `release.yml` / semantic version tagging — still a 0-byte placeholder,
  tracked separately (audit Part F4 also flagged this).
- No canary/progressive delivery (Argo Rollouts) — this is a straight
  RollingUpdate per the existing Deployment specs, matching the audit's
  "only blue-green exists today" framing; canary is future work.
- `ARGOCD_SERVER`/`ARGOCD_AUTH_TOKEN` are not configured by this change —
  until they are, the production job pushes the promotion commit and logs
  a clear warning that sync is still a manual `argocd app sync` step.
