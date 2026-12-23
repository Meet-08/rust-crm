-- add optional notes field to activities.
ALTER TABLE activities
ADD COLUMN notes TEXT NOT NULL DEFAULT '';
