# Argo CD — Senti GitOps deployment

Closes the audit finding that `deploy.yml`/`release.yml` were 0-byte
placeholders implying deploy automation that didn't exist
(`SENTI_V2_MULTI_PERSONA_AUDIT_2026-08-06.md`, Part F4 / consolidated D#4).

## Model

- **Argo CD** (running in-cluster) is the only thing that ever applies
  manifests to Kubernetes. CI never runs `kubectl apply`.
- **CI's job** (`.github/workflows/deploy.yml`) is only to bump image tags
  in `infrastructure/kustomize/overlays/{staging,production}/kustomization.yaml`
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

## Image tags (C-6)

The base manifests under `infrastructure/kubernetes/` still say `:latest`.
Both overlays pin every service image with the `images:` transformer to the
placeholder tag `unset-bumped-by-deploy-workflow`, which is not a real image:
syncing an overlay before its first bump fails loudly (ImagePullBackOff)
instead of running an unreviewed `:latest`. `deploy.yml` overwrites those
entries with `kustomize edit set image` on every deploy.
`python scripts/ci/check_no_latest_images.py` (a step in the CI security job)
renders both overlays and fails on any `:latest` or untagged image;
`--reject-placeholder` also fails on an un-bumped placeholder (use it as a
pre-deploy gate).

## Releasing (C-4)

1. Set `version` in the root `package.json`, merge to `master`.
2. `git tag vX.Y.Z && git push origin vX.Y.Z`.
3. `.github/workflows/release.yml` verifies the tag matches `package.json`
   (and the root `Cargo.toml` `[workspace.package]` version if one is ever
   added; today it has none), checks the commit is on the default branch,
   builds changelog notes from commit subjects since the previous tag
   (`scripts/release/changelog.py`), and creates the GitHub Release.
4. It does **not** deploy. Deploy explicitly, using the image tag CI built for
   that commit (`sha-<7-char sha>`):
   `gh workflow run deploy.yml -f environment=staging -f image_tag=sha-abc1234`,
   then the same with `environment=production` (approval-gated).

## What this does not yet do

- `release.yml` (C-4) creates a GitHub Release from a `vX.Y.Z` tag but never
  deploys; see "Releasing" above. It is untested on real GitHub.
- Canary releases are written but switched off. `infrastructure/kustomize/components/canary/` turns the gateway into
  an Argo Rollouts canary (10%, 30%, 60%, then all, each step checked against the SLOs in Prometheus). Before adding
  it to an overlay: install the Argo Rollouts controller, set the Prometheus address in `analysis.yaml`, and have the
  scrape job copy the pod label `release-track` to `release_track`. It has never run on a cluster.
- `ARGOCD_SERVER`/`ARGOCD_AUTH_TOKEN` are not configured by this change —
  until they are, the production job pushes the promotion commit and logs
  a clear warning that sync is still a manual `argocd app sync` step.
