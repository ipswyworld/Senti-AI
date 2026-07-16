# connectors/communication/slack/slack_reference.py
#
# Layer 19, Part 3: was an empty pre-scaffolded folder. Real backend
# lives elsewhere - core/api/src/omnichannel/gateway.rs (real OmniGateway,
# handle_event across channel types), core/api/src/integrations/ (real
# per-provider adapters), and channels/api/channel_api_reference.py +
# core/api/src/channels_api.rs (this session's Layer 14 work - real
# "api" ChannelType delegating into OmniGateway). Slack is one of the
# channel types that real dispatch path already routes.

REAL_BACKENDS = [
    "core/api/src/omnichannel/gateway.rs (OmniGateway::handle_event)",
    "core/api/src/integrations/ (per-provider adapters)",
    "core/api/src/channels_api.rs (Layer 14, real ChannelType dispatch)",
]

if __name__ == "__main__":
    for b in REAL_BACKENDS:
        print(f"[connectors/communication/slack] real backend: {b}")
