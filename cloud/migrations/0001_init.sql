CREATE TABLE user (
    id      INTEGER PRIMARY KEY,
    name    TEXT    NOT NULL UNIQUE,
    pass    TEXT    NOT NULL,
    created INTEGER NOT NULL
);

CREATE TABLE session (
    id      INTEGER PRIMARY KEY,
    token   TEXT    NOT NULL UNIQUE,
    user_id INTEGER NOT NULL REFERENCES user(id) ON DELETE CASCADE,
    device  TEXT    NOT NULL,
    created INTEGER NOT NULL,
    seen    INTEGER NOT NULL
);

CREATE TABLE entry (
    seq     INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL REFERENCES user(id) ON DELETE CASCADE,
    kind    TEXT    NOT NULL,
    uid     TEXT    NOT NULL,
    data    TEXT    NOT NULL,
    session INTEGER NOT NULL,
    UNIQUE (user_id, kind, uid)
);
CREATE INDEX entry_by_user ON entry(user_id, seq);

CREATE TABLE login_fail (
    ip TEXT    NOT NULL,
    at INTEGER NOT NULL
);
CREATE INDEX login_fail_by_ip ON login_fail(ip, at);
