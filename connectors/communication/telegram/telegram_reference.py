# connectors/communication/telegram/telegram_reference.py
#
# Layer 19, Part 3: was an empty pre-scaffolded folder. Same real
# backend as connectors/communication/slack/ - see that folder's
# slack_reference.py for the full real-backend list
# (core/api/src/omnichannel/gateway.rs, core/api/src/integrations/,
# core/api/src/channels_api.rs). Telegram is one of the channel types
# that real dispatch path already routes.

REAL_BACKENDS = [
    "core/api/src/omnichannel/gateway.rs (OmniGateway::handle_event)",
    "core/api/src/integrations/ (per-provider adapters)",
    "core/api/src/channels_api.rs (Layer 14, real ChannelType dispatch)",
]

if __name__ == "__main__":
    for b in REAL_BACKENDS:
        print(f"[connectors/communication/telegram] real backend: {b}")
