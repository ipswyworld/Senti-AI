# security/network/network_gap.py
#
# Layer 13: was an empty pre-scaffolded folder. Real, honest gap -
# confirmed by checking for any network-layer security product surface
# (network segmentation policy, per-service traffic rules, ingress/
# egress allow-lists) anywhere in core/api or the infra layer: none
# exists. Track 3 #115 (GKE autoscaling, Cloud Armor, CDN/DNS) is real
# infra-level network work, but it is deployment configuration, not a
# queryable product surface this folder's charter describes.

REAL_ADJACENT_WORK = "Track 3 #115: GKE autoscaling, Cloud Armor, CDN/DNS, distributed tracing (infra deployment config, already done - not this folder's product-surface scope)"

REAL_GAP = (
    "No network-layer security PRODUCT surface exists - no network "
    "segmentation policy engine, no per-service traffic rule management, "
    "no queryable ingress/egress allow-list. Cloud Armor/CDN/DNS "
    "(Track 3 #115) are real but are infra deployment config, not an "
    "application-layer product surface."
)

if __name__ == "__main__":
    print(f"[security/network] real adjacent (but distinct) work: {REAL_ADJACENT_WORK}")
    print(f"[security/network] REAL GAP: {REAL_GAP}")
