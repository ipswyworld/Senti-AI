-- migrations/20250101000051_ui_runtime_nav.sql
--
-- Track 2 [Backend] #1/#2: Response Composer + Senti UI Runtime, and
-- Open Items #2: Notification Center, now have real frontend pages
-- (senti_control_centre/src/pages/tools/{Compose,NotificationCenter}.tsx)
-- at nav keys 'tools.compose'/'tools.notifications'
-- (WorkstationLayout.tsx's ALL_NAV_SECTIONS). Additive, idempotent
-- UPDATE rather than editing the already-applied
-- 20250101000020_senti_control_center.sql seed migration directly -
-- appends the keys only where not already present, on the superadmin
-- template first (the role this session has been verifying end-to-end)
-- so the pages are actually reachable via the sidebar rather than
-- routed-but-orphaned.

UPDATE workspace_templates
SET nav_sections = array_append(nav_sections, 'tools.compose')
WHERE template_key = 'superadmin'
  AND NOT ('tools.compose' = ANY(nav_sections));

UPDATE workspace_templates
SET nav_sections = array_append(nav_sections, 'tools.notifications')
WHERE template_key = 'superadmin'
  AND NOT ('tools.notifications' = ANY(nav_sections));
