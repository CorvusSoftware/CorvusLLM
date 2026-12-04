-- SPDX-License-Identifier: AGPL-3.0-only
CREATE TABLE history_metadata (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    last_revision INTEGER NOT NULL CHECK (last_revision >= 0)
) STRICT;

INSERT INTO history_metadata VALUES (1, 0);

CREATE TABLE conversations (
    id TEXT PRIMARY KEY NOT NULL
        CHECK (length(CAST(id AS BLOB)) BETWEEN 1 AND 128),
    revision INTEGER NOT NULL CHECK (revision > 0)
) STRICT;

CREATE TABLE turns (
    conversation_id TEXT NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    position INTEGER NOT NULL CHECK (position BETWEEN 0 AND 127),
    user_text TEXT NOT NULL CHECK (length(CAST(user_text AS BLOB)) BETWEEN 1 AND 65536),
    assistant_text TEXT NOT NULL CHECK (length(CAST(assistant_text AS BLOB)) <= 262144),
    model_id TEXT NOT NULL CHECK (length(CAST(model_id AS BLOB)) BETWEEN 1 AND 256),
    location INTEGER NOT NULL CHECK (location IN (0, 1)),
    status INTEGER NOT NULL CHECK (status BETWEEN 0 AND 5),
    PRIMARY KEY (conversation_id, position)
) STRICT;

PRAGMA application_id = 1129271894;
PRAGMA user_version = 1;
