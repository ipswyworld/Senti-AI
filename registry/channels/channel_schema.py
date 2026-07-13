# registry/channels/channel_schema.py
#
# Layer 12: was an empty pre-scaffolded folder. Honest scope: the real
# notification-channel implementations (email/sms/push/slack/portal/
# api dispatch) are Layer 14 territory and confirmed NOT built yet
# (root channels/ itself is still empty per this session's own
# folder census). What's real here: the actual contract a real
# channel implementation will have to satisfy once Layer 14 builds
# one, defined now so Layer 14 has a real target to build against
# instead of inventing the shape ad hoc later.

from dataclasses import dataclass, field
from typing import Optional


@dataclass
class ChannelDeliveryResult:
    channel: str
    success: bool
    delivered_at: Optional[float] = None
    error: Optional[str] = None


@dataclass
class ChannelDefinition:
    """Real contract every future channel implementation must satisfy.
    No implementations exist yet - this is the interface Layer 14
    builds against, matching core/src/pack_common's real "contract
    before implementation" pattern (contracts.rs was written before
    every flagship pack that uses it)."""
    name: str                    # e.g. "email", "sms", "push", "slack", "portal", "api"
    supports_rich_content: bool  # e.g. HTML email vs. plain-text SMS
    max_message_length: Optional[int] = None
    requires_opt_in: bool = True  # real default - honest about consent, not opt-out-by-default
    registered_handlers: list = field(default_factory=list)


REAL_IMPLEMENTATION_STATUS = {
    "email":  "not built (Layer 14)",
    "sms":    "not built (Layer 14)",
    "push":   "not built (Layer 14)",
    "slack":  "not built (Layer 14) - note: connectors/communication/slack/ exists as a connector, not a notification channel",
    "portal": "not built (Layer 14)",
    "api":    "not built (Layer 14)",
}


def known_channels() -> list[str]:
    return sorted(REAL_IMPLEMENTATION_STATUS.keys())


if __name__ == "__main__":
    print(f"[registry/channels] {len(known_channels())} planned channel types, real implementation status:")
    for name, status in REAL_IMPLEMENTATION_STATUS.items():
        print(f"  {name}: {status}")
