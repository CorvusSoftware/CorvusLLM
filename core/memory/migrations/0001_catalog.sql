-- SPDX-License-Identifier: AGPL-3.0-only
CREATE TABLE model_registrations (
    id TEXT PRIMARY KEY NOT NULL CHECK (length(CAST(id AS BLOB)) BETWEEN 1 AND 135),
    kind INTEGER NOT NULL CHECK (kind IN (0, 1)),
    source TEXT NOT NULL CHECK (length(CAST(source AS BLOB)) BETWEEN 1 AND 128),
    bytes INTEGER,
    license TEXT,
    CHECK (
        (kind = 0 AND bytes IS NOT NULL AND bytes BETWEEN 24 AND 8589934592
            AND license IS NOT NULL AND length(CAST(license AS BLOB)) BETWEEN 1 AND 512)
        OR (kind = 1 AND bytes IS NULL AND license IS NULL)
    )
) STRICT;

CREATE TABLE catalog_preference (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    model_id TEXT REFERENCES model_registrations(id) ON DELETE SET NULL
) STRICT;

INSERT INTO catalog_preference VALUES (1, NULL);

PRAGMA application_id = 1129271895;
PRAGMA user_version = 1;
