-- reports are expcected as csv only, so the format column is not needed.
ALTER TABLE reports
DROP COLUMN format;