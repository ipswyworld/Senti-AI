// apps/mobile/personal/src/lib/notificationSocket.ts
//
// Real WS client mirroring apps/web/personal/src/components/
// NotificationBell.jsx's connect/reconnect/parse pattern exactly
// (same endpoint, same query-string token auth, same 10s reconnect
// backoff, same `{ event: "notification", payload }` message shape -
// confirmed against core/api/src/api/ws/hub.rs's USER_HUB/publish_user,
// which is what actually emits these frames). Uses the global
// `WebSocket` React Native ships natively - no extra dependency.
//
// Exposes a single subscribeToNotifications() so screens can plug in
// via useEffect without duplicating the connection/reconnect logic.
import { getToken } from './api';

const WS_TOKEN_REFRESH_MS = 10_000;

// Mirrors api.ts's BASE_URL resolution (react-native-config's
// Config.API_BASE_URL, falling back to the Android emulator loopback
// alias) so this socket always points at the same backend as the REST
// client.
import Config from 'react-native-config';

const BASE_URL: string = Config.API_BASE_URL || 'http://10.0.2.2:8000';
const WS_BASE_URL = BASE_URL.replace(/^http/, 'ws');

export interface NotificationEvent {
  event: string;
  payload: unknown;
}

// Subscribes to the real user-scoped notification socket
// (/api/v2/ws/user?token=...). Returns an unsubscribe function that
// tears down the socket and cancels any pending reconnect - callers
// use it as a useEffect cleanup.
//
// Honest degrade: if there's no stored token (not signed in) this
// simply never connects and returns a no-op cleanup - it does not
// fabricate a connected state.
export function subscribeToNotifications(
  onNotification: (payload: unknown) => void,
): () => void {
  let socket: WebSocket | null = null;
  let reconnectTimer: ReturnType<typeof setTimeout> | null = null;
  let cancelled = false;

  const connect = async () => {
    if (cancelled) return;
    const token = await getToken();
    if (!token) {
      // Not signed in (yet, or anymore) - retry the token check on the
      // same cadence as the reconnect loop rather than connecting with
      // no auth (which the server would just reject).
      reconnectTimer = setTimeout(connect, WS_TOKEN_REFRESH_MS);
      return;
    }

    const wsUrl = `${WS_BASE_URL}/api/v2/ws/user?token=${encodeURIComponent(token)}`;

    try {
      socket = new WebSocket(wsUrl);
    } catch {
      // Real connection construction failure (e.g. malformed URL) -
      // don't crash the screen, just retry on the same backoff.
      reconnectTimer = setTimeout(connect, WS_TOKEN_REFRESH_MS);
      return;
    }

    socket.onmessage = (e: any) => {
      try {
        const msg: NotificationEvent = JSON.parse(e.data);
        if (msg.event === 'notification') {
          onNotification(msg.payload);
        }
      } catch {
        // Malformed frame - ignore, same as the web client.
      }
    };

    socket.onclose = () => {
      if (cancelled) return;
      // Same fixed 10s reconnect backoff as NotificationBell.jsx.
      reconnectTimer = setTimeout(connect, WS_TOKEN_REFRESH_MS);
    };

    socket.onerror = () => {
      socket?.close();
    };
  };

  connect();

  return () => {
    cancelled = true;
    if (reconnectTimer) clearTimeout(reconnectTimer);
    socket?.close();
  };
}
