-- migrations/20250101000133_command_centre_nav.sql
--
-- Sidebar keys for the command centre pages (senti_control_centre/src/pages/command). Without a key here a routed
-- page never appears in anyone's sidebar (same reason as migration 51).
UPDATE workspace_templates t
   SET nav_sections = t.nav_sections || ARRAY(
           SELECT k.key FROM unnest(g.keys) WITH ORDINALITY AS k(key, ord)
            WHERE NOT (k.key = ANY(t.nav_sections)) ORDER BY k.ord)
  FROM (VALUES
    ('superadmin',  ARRAY['command.connectors','command.releases','command.roadmap','command.support','command.data-quality',
                          'command.ai-quality','command.financial-intelligence','command.trust','command.topology']),
    ('executive',   ARRAY['command.roadmap','command.support','command.financial-intelligence']),
    ('engineering', ARRAY['command.connectors','command.releases','command.topology']),
    ('data_ml',     ARRAY['command.data-quality','command.ai-quality']),
    ('finance',     ARRAY['command.financial-intelligence']),
    ('compliance',  ARRAY['command.financial-intelligence','command.trust']),
    ('security',    ARRAY['command.trust','command.topology']),
    ('support',     ARRAY['command.support'])
  ) AS g(template_key, keys)
 WHERE t.template_key = g.template_key;
