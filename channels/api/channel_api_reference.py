# channels/api/channel_api_reference.py
#
# Layer 14: was an empty pre-scaffolded folder. Real: the "api"
# ChannelType (core/api/src/omnichannel/identity.rs's ChannelType::API
# variant already existed, never populated) - a real, synchronous,
# authenticated channel, built on core/api/src/channels_api.rs. Real
# delegation, not a second dispatch pipeline: builds a real
# NormalizedEvent and calls the same omnichannel::gateway::OmniGateway::
# handle_event every other channel (Telegram, WhatsApp, SMS) already
# uses.

REAL_ENDPOINT = "POST /api/v2/channels/api/message"
REAL_BACKEND = "core/api/src/channels_api.rs -> omnichannel::gateway::OmniGateway::handle_event"

REAL_NOTE = (
    "Not a cross-channel management surface - that's channels/portal/. "
    "This IS one channel (channel_type='api'), for callers who already "
    "hold a Senti JWT and want a synchronous request/response instead "
    "of registering a webhook."
)

if __name__ == "__main__":
    print(f"[channels/api] real endpoint: {REAL_ENDPOINT}")
    print(f"[channels/api] real backend: {REAL_BACKEND}")
    print(f"[channels/api] {REAL_NOTE}")
