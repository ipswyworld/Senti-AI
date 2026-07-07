// frontend/apps/superadmin/src/hooks/useWebSocket.ts

import { useEffect, useRef, useCallback } from 'react';
import { useAuthStore } from '../stores/authStore';
import { useNotificationStore } from '../stores/notificationStore';
import { queryClient } from '../lib/queryClient';

const WS_URL = import.meta.env.VITE_WS_URL || 'ws://localhost:8000/api/v2/ws/admin';

export function useAdminWebSocket() {
  const ws     = useRef<WebSocket | null>(null);
  const token  = useAuthStore(s => s.token);
  const addNotif = useNotificationStore(s => s.add);

  const connect = useCallback(() => {
    if (!token) return;
    ws.current = new WebSocket(`${WS_URL}?token=${token}`);

    ws.current.onmessage = (evt) => {
      try {
        const msg = JSON.parse(evt.data);
        switch (msg.type) {
          case 'node_heartbeat':
            queryClient.setQueryData(['nodes'], (old: any) => {
              if (!old?.nodes) return old;
              const nodes = old.nodes.map((n: any) =>
                n.node_id === msg.data.node_id ? { ...n, ...msg.data } : n
              );
              return { ...old, nodes };
            });
            break;
          case 'security_alert':
            addNotif({
              type:    msg.data.severity === 'critical' ? 'error' : 'warning',
              title:   'Security Alert',
              message: msg.data.details?.description || msg.data.event_type,
            });
            queryClient.invalidateQueries({ queryKey: ['security-events'] });
            break;
          case 'incident_created':
            addNotif({ type:'error', title:'New Incident', message: msg.data.title });
            queryClient.invalidateQueries({ queryKey: ['incidents'] });
            break;
          case 'service_down':
            addNotif({ type:'error', title:'Service Down', message: `${msg.data.service} is unreachable` });
            queryClient.invalidateQueries({ queryKey: ['service-health'] });
            break;
          case 'approval_submitted':
            addNotif({ type:'info', title:'Approval Needed', message: msg.data.operation_type });
            queryClient.invalidateQueries({ queryKey: ['approvals'] });
            break;
        }
      } catch {}
    };

    ws.current.onclose = () => {
      setTimeout(connect, 5_000);
    };
  }, [token, addNotif]);

  useEffect(() => {
    connect();
    return () => ws.current?.close();
  }, [connect]);
}
