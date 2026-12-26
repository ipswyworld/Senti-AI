-- migrations/20250101000135_teams.sql
--
-- A-23: a team was only a word typed on each staff member. It is now a record with a department and a lead.
-- team_members.team stays as the name, so every existing reader and writer keeps working: the triggers below keep
-- the name and the link in step, whichever of the two is written.

CREATE TABLE IF NOT EXISTS teams (
    team_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    name         TEXT        NOT NULL CHECK (btrim(name) <> ''),
    department   TEXT,
    description  TEXT,
    lead_user_id UUID        REFERENCES team_members(user_id) ON DELETE SET NULL,
    is_active    BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
-- "Payments" and "payments" are one team.
CREATE UNIQUE INDEX IF NOT EXISTS uq_teams_name ON teams (lower(btrim(name)));

ALTER TABLE team_members ADD COLUMN IF NOT EXISTS team_id UUID REFERENCES teams(team_id) ON DELETE SET NULL;
CREATE INDEX IF NOT EXISTS idx_team_members_team_id ON team_members (team_id);

INSERT INTO teams (name, department)
SELECT DISTINCT ON (lower(btrim(team))) btrim(team), department
  FROM team_members
 WHERE btrim(COALESCE(team, '')) <> ''
 ORDER BY lower(btrim(team)), created_at
ON CONFLICT DO NOTHING;

CREATE OR REPLACE FUNCTION team_members_link_team() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    -- The link was set directly: take the name from it.
    IF NEW.team_id IS NOT NULL AND (TG_OP = 'INSERT' OR NEW.team_id IS DISTINCT FROM OLD.team_id) THEN
        SELECT name INTO NEW.team FROM teams WHERE team_id = NEW.team_id;
        RETURN NEW;
    END IF;
    -- The link was cleared (also when its team is deleted) and the name was left alone.
    IF TG_OP = 'UPDATE' AND NEW.team_id IS NULL AND OLD.team_id IS NOT NULL AND NEW.team IS NOT DISTINCT FROM OLD.team THEN
        NEW.team := NULL;
        RETURN NEW;
    END IF;
    IF btrim(COALESCE(NEW.team, '')) = '' THEN
        NEW.team := NULL;
        NEW.team_id := NULL;
        RETURN NEW;
    END IF;
    INSERT INTO teams (name, department) VALUES (btrim(NEW.team), NEW.department) ON CONFLICT DO NOTHING;
    SELECT team_id, name INTO NEW.team_id, NEW.team FROM teams WHERE lower(btrim(name)) = lower(btrim(NEW.team));
    RETURN NEW;
END $$;

DROP TRIGGER IF EXISTS trg_team_members_link_team ON team_members;
CREATE TRIGGER trg_team_members_link_team
    BEFORE INSERT OR UPDATE OF team, team_id ON team_members
    FOR EACH ROW EXECUTE FUNCTION team_members_link_team();

-- Link the members that already name a team.
UPDATE team_members SET team = team WHERE btrim(COALESCE(team, '')) <> '';

CREATE OR REPLACE FUNCTION teams_rename_members() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    UPDATE team_members SET team = NEW.name WHERE team_id = NEW.team_id;
    RETURN NULL;
END $$;

DROP TRIGGER IF EXISTS trg_teams_rename_members ON teams;
CREATE TRIGGER trg_teams_rename_members
    AFTER UPDATE OF name ON teams
    FOR EACH ROW WHEN (OLD.name IS DISTINCT FROM NEW.name) EXECUTE FUNCTION teams_rename_members();

-- Staff-only: no app_user policy, so a customer connection sees nothing.
ALTER TABLE teams ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS bypass_rls ON teams;
CREATE POLICY bypass_rls ON teams AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);
