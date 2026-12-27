-- Rollback for 20250101000135_teams.sql. team_members.team keeps each member's team name; leads and descriptions are lost.
DROP TRIGGER IF EXISTS trg_teams_rename_members ON teams;
DROP TRIGGER IF EXISTS trg_team_members_link_team ON team_members;
DROP FUNCTION IF EXISTS teams_rename_members();
DROP FUNCTION IF EXISTS team_members_link_team();
ALTER TABLE team_members DROP COLUMN IF EXISTS team_id;
DROP TABLE IF EXISTS teams;
