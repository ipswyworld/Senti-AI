# connectors/enterprise/enterprise_gap.py
#
# Layer 19, Part 3: was an empty pre-scaffolded folder. Real, honest
# gap - no enterprise-directory/SSO connector (Okta, Azure AD, generic
# SAML/SCIM provisioning) exists anywhere in this codebase. Distinct
# from core/api's own JWT auth (real, internal) - this folder is for
# connecting to an *external* enterprise identity provider, which
# hasn't been built.

REAL_GAP = "No external enterprise SSO/directory connector (Okta, Azure AD, SAML/SCIM) exists. core/api's own JWT auth is real but internal; bridging to a third-party IdP is unbuilt."

if __name__ == "__main__":
    print(f"[connectors/enterprise] REAL GAP: {REAL_GAP}")
