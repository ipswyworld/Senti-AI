// apps/mobile/personal/src/lib/threadSocket.ts
//
// Real cross-device chat sync, mirroring apps/web/personal/src/pages/
// Chat.jsx's thread-scoped WebSocket exactly (same endpoint shape -
// /api/v2/ws?thread_id=...&token=..., same `{event:"message",
// payload}` frame parsed from core/api/src/api/ws/hub.rs's thread-keyed
// HUB/publish() - confirmed by reading that handler before writing
// this). This is a *different* channel from notificationSocket.ts's
// user-scoped /api/v2/ws/user (that one is for account-wide alerts;
// this one carries only messages for the specific thread currently
// open, so a message landing in this thread from another device -
// web, or a second phone signed into the same account - appears live
// instead of only showing up on the next manual reload).
import { getToken } from './api';
import Config from 'react-native-config';

const BASE_URL: string = Config.API_BASE_URL || 'http://10.0.2.2:8000';
const WS_BASE_URL = BASE_URL.replace(/^http/, 'ws');
const RECONNECT_MS = 10_000;

export interface ThreadMessageEvent {
  event: string;
  payload: {
    message_id: string;
    role: string;
    content: string;
    fee_used?: boolean;
    response_type?: string;
    latency_ms?: number;
    blocks?: unknown[] | null;
  };
}

// Subscribes to live message pushes for one thread. Returns an
// unsubscribe function (tears down the socket + cancels any pending
// reconnect) - callers use it as a useEffect cleanup keyed on
// threadId, exactly like the web client re-opens the socket whenever
// the active thread changes.
//
// Honest degrade: no stored token -> never connects, no fake
// "connected" state. A message for a thread that isn't open simply
// isn't received, since the connection itself is thread-scoped -
// there's nothing to filter client-side.
export function subscribeToThread(
  threadId: string,
  onMessage: (payload: ThreadMessageEvent['payload']) => void,
): () => void {
  let socket: WebSocket | null = null;
  let reconnectTimer: ReturnType<typeof setTimeout> | null = null;
  let cancelled = false;

  const connect = async () => {
    if (cancelled) return;
    const token = await getToken();
    if (!token) {
      reconnectTimer = setTimeout(connect, RECONNECT_MS);
      return;
    }

    const wsUrl = `${WS_BASE_URL}/api/v2/ws?thread_id=${encodeURIComponent(threadId)}&token=${encodeURIComponent(token)}`;

    try {
      socket = new WebSocket(wsUrl);
    } catch {
      reconnectTimer = setTimeout(connect, RECONNECT_MS);
      return;
    }

    socket.onmessage = (e: any) => {
      try {
        const msg: ThreadMessageEvent = JSON.parse(e.data);
        if (msg.event === 'message' && msg.payload?.message_id) {
          onMessage(msg.payload);
        }
      } catch {
        // Malformed frame - ignore, same as web.
      }
    };

    socket.onclose = () => {
      if (cancelled) return;
      reconnectTimer = setTimeout(connect, RECONNECT_MS);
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
