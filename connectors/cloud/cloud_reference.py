# connectors/cloud/cloud_reference.py
#
# Layer 19, Part 3: was an empty pre-scaffolded folder. Real backend:
# sdk/go/adapters/ (verified directly - real provider.go interface +
# registry.go + aws_adapter.go + gcp_adapter.go + hf_adapter.go).
# CORRECTION to this plan's own table: the plan assumed Oracle/Hetzner/
# DigitalOcean adapters also exist there - direct verification found
# only AWS, GCP, and Hugging Face adapters are real today. Recorded
# honestly rather than repeating the unverified claim.

REAL_BACKEND = "sdk/go/adapters/"
REAL_ADAPTERS = ["aws_adapter.go", "gcp_adapter.go", "hf_adapter.go"]
NOT_YET_REAL = ["oracle", "hetzner", "digitalocean"]  # named in this plan's table but not found on disk

if __name__ == "__main__":
    print(f"[connectors/cloud] real backend: {REAL_BACKEND}")
    print(f"[connectors/cloud] real adapters: {REAL_ADAPTERS}")
    print(f"[connectors/cloud] NOT yet real (plan overstated this): {NOT_YET_REAL}")
