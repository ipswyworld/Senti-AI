// senti_control_centre/src/components/WidgetGrid.tsx
//
// Task #220/#221 — role-adaptive widget grid.
//
// Renders a subset of `WIDGETS` (senti_control_centre/src/lib/widgetRegistry.tsx)
// in the app's existing `.grid-2` card grid (see WorkstationLayout's STYLE
// block), ordered by an explicit `widgetIds` list. Callers decide the
// ordering: Dashboard.tsx passes GET /api/v2/my-day's real `priority_widgets`
// field when present (server-computed, role_category-driven — see
// core/api/src/api/my_day.rs's `priority_widgets_for_category`), falling
// back to widgetRegistry's own static `ROLE_CATEGORY_WIDGETS[category]`
// table when the caller has no resolved priority list (e.g. non-staff
// tiers, or a role_category the backend doesn't recognize).
//
// This component owns no data fetching itself — every widget renders off
// the same `WidgetContext` Dashboard.tsx already assembles from its
// existing useQuery calls, so there is exactly one set of network
// requests backing both the DB-driven `components` path and this
// fallback path.

import type { WidgetContext } from '../lib/widgetRegistry';
import { WIDGETS } from '../lib/widgetRegistry';

export interface WidgetGridProps {
  widgetIds: string[];
  ctx: WidgetContext;
  columns?: 1 | 2 | 3;
}

export function WidgetGrid({ widgetIds, ctx, columns = 2 }: WidgetGridProps) {
  const resolved = widgetIds
    .map(id => WIDGETS[id])
    .filter((w): w is NonNullable<typeof w> => !!w);

  if (!resolved.length) return null;

  const gridClass = columns === 1 ? '' : columns === 3 ? 'grid-3' : 'grid-2';

  if (columns === 1) {
    return (
      <div style={{ display: 'flex', flexDirection: 'column' }}>
        {resolved.map(widget => (
          <div key={widget.id}>{widget.render(ctx)}</div>
        ))}
      </div>
    );
  }

  return (
    <div className={gridClass} style={{ alignItems: 'start' }}>
      {resolved.map(widget => (
        <div key={widget.id}>{widget.render(ctx)}</div>
      ))}
    </div>
  );
}

export default WidgetGrid;
