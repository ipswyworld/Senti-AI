# connectors/communication/whatsapp/whatsapp_reference.py
#
# Layer 19, Part 3: was an empty pre-scaffolded folder. Real backend:
# core/api/src/api/handlers/whatsapp.rs (confirmed present, real,
# dedicated WhatsApp handler - not routed only through the generic
# OmniGateway path the other communication/ folders use), plus
# core/api/src/omnichannel/gateway.rs and core/api/src/channels_api.rs
# for the shared channel dispatch layer.

REAL_BACKENDS = [
    "core/api/src/api/handlers/whatsapp.rs (dedicated WhatsApp handler)",
    "core/api/src/omnichannel/gateway.rs (OmniGateway::handle_event)",
    "core/api/src/channels_api.rs (Layer 14, real ChannelType dispatch)",
]

if __name__ == "__main__":
    for b in REAL_BACKENDS:
        print(f"[connectors/communication/whatsapp] real backend: {b}")
