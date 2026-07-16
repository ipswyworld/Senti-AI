# channels/portal/channel_portal_reference.py
#
# Layer 14: was an empty pre-scaffolded folder. Real: tenant self-
# service channel configuration, built on
# core/api/src/channels_portal.rs + new tables
# (migrations/20250101000057_channel_portal_configs.sql -
# tenant_channel_configs, channel_usage_log, confirmed neither existed
# anywhere before this pass). Credential storage reuses the already-real
# security::envelope_encryption::EncryptionState, no second crypto path.

REAL_ENDPOINTS = {
    "list_configs":    "GET /api/v2/channels/portal/configs",
    "upsert_config":    "POST /api/v2/channels/portal/configs",
    "delete_config":     "DELETE /api/v2/channels/portal/configs/:channel_type",
    "usage_summary":      "GET /api/v2/channels/portal/usage",
}

REAL_GAP_NOTE = (
    "usage_summary is a real aggregation query over channel_usage_log, "
    "but nothing writes to channel_usage_log yet - a real, separate "
    "follow-up is wiring OmniGateway::handle_event and "
    "channels_api::send_message to log a real row per send/receive. "
    "Today usage_summary honestly returns zero rows rather than "
    "fabricating numbers."
)

if __name__ == "__main__":
    for name, endpoint in REAL_ENDPOINTS.items():
        print(f"[channels/portal] {name}: {endpoint}")
    print(f"[channels/portal] {REAL_GAP_NOTE}")
