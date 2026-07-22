// senti_control_centre/src/lib/useApprovalGate.ts
//
// #223: staged/preview approval flow for destructive admin actions.
// roles.ts already carries a real `requiresApproval: boolean` on every
// one of its 215 role objects, but nothing in the UI ever read it before
// this - destructive actions (user suspension, role assignment, etc.)
// always executed immediately regardless of the acting staff member's
// role. This hook is the single real gate: if the CURRENT logged-in
// staff member's role requires approval, the action is not executed
// directly - instead a real pending approval_requests row is created
// (core/api/src/api/handlers/approvals.rs::submit_approval, the exact
// same endpoint Approvals.tsx already lists/decides from) and the
// caller is told an approver must act first.
//
// Deliberately NOT a parallel mechanism: no new table, no new "gate"
// concept server-side - this reuses the real maker-checker
// approval_requests lifecycle that already existed for finance ops.

import { useCallback } from 'react';
import { useAuthStore } from '../stores/authStore';
import { useNotificationStore } from '../stores/notificationStore';
import { getRoleByKey } from './roles';
import { adminApi } from './api';

export interface ApprovalGateOptions {
  /** Must be one of approvals.rs::submit_approval's ALLOWED_OPS. */
  operationType: string;
  /** Short human description shown in the notification, e.g. "suspend user jane@acme.com". */
  description: string;
  /** Arbitrary JSON payload describing exactly what would happen — stored on the approval record for the reviewer to see. */
  data?: Record<string, any>;
  /** A stable identifier for the affected record (user hash, role assignment id, etc). */
  sourceId?: string;
}

export function useApprovalGate() {
  const user = useAuthStore(s => s.user);
  const addNotif = useNotificationStore(s => s.add);

  const roleInfo = user?.role ? getRoleByKey(user.role) : undefined;
  const requiresApproval = !!roleInfo?.requiresApproval;

  /**
   * Runs `execute` immediately if the acting role doesn't require
   * approval. Otherwise queues a real pending approval request and
   * returns without running `execute` — the caller is responsible for
   * not treating this as "done" (e.g. don't optimistically update the
   * row's status in the UI).
   */
  const gate = useCallback(
    async <T,>(opts: ApprovalGateOptions, execute: () => Promise<T> | T): Promise<{ executed: true; result: T } | { executed: false }> => {
      if (!requiresApproval) {
        const result = await execute();
        return { executed: true, result };
      }

      try {
        await adminApi.submitApproval({
          operation_type: opts.operationType,
          operation_data: { description: opts.description, ...(opts.data || {}) },
          requested_by:   user?.user_id || user?.display_name || 'unknown',
          source_id:      opts.sourceId,
        });
        addNotif({
          type: 'info',
          title: 'Approval required',
          message: `${roleInfo?.name || user?.role} actions of this kind need a second reviewer's sign-off. A pending approval request was created — this action will not take effect until it's approved.`,
        });
      } catch (e: any) {
        addNotif({ type: 'error', title: 'Could not queue approval request', message: e.message || String(e) });
      }
      return { executed: false };
    },
    [requiresApproval, roleInfo, user, addNotif],
  );

  return { gate, requiresApproval, roleInfo };
}
