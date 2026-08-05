CREATE TABLE IF NOT EXISTS user (
                                    id         INTEGER PRIMARY KEY AUTOINCREMENT,
                                    username   TEXT    NOT NULL UNIQUE,
                                    argon2id   TEXT    NOT NULL,
                                    created_at INTEGER NOT NULL DEFAULT (unixepoch())
);

CREATE INDEX idx_user_username ON user (username);

CREATE TABLE gauge_category
(
    code        TEXT PRIMARY KEY,
    label       TEXT NOT NULL,
    color       TEXT NOT NULL,
    created_at  TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at  TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE gauge
(
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    x           REAL NOT NULL,
    y           REAL NOT NULL,
    rotation    INTEGER NOT NULL DEFAULT 0,
    name        TEXT,
    category    TEXT NOT NULL,
    number      INTEGER NOT NULL,
    width_px    INTEGER NOT NULL,
    height_px   INTEGER NOT NULL,
    shape       TEXT    NOT NULL DEFAULT 'rectangle',
    user_id     INTEGER,
    custom_points TEXT,
    created_at  TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at  TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,

    FOREIGN KEY (category) REFERENCES gauge_category (code) ON DELETE RESTRICT,
    FOREIGN KEY (user_id) REFERENCES user (id) ON DELETE SET NULL
);

CREATE INDEX idx_gauge_name ON gauge (name);
CREATE INDEX idx_gauge_category ON gauge (category);
CREATE INDEX idx_gauge_number ON gauge (number);
CREATE INDEX idx_gauge_user_id ON gauge (user_id);