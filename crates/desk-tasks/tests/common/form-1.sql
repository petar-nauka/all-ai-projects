-- The first form of the database, as it was given to the user, with three tasks. Never edited.
CREATE TABLE projects (
    id        INTEGER PRIMARY KEY,
    folder    TEXT NOT NULL,
    lead      INTEGER,
    last_turn INTEGER NOT NULL DEFAULT 0
) STRICT;
-- One press of the button that approves. A key that is here makes nothing again.
CREATE TABLE approvals (
    id  INTEGER PRIMARY KEY,
    key TEXT NOT NULL UNIQUE
) STRICT;
-- AUTOINCREMENT: a number is not used again, not even after its task was removed.
-- `files`, `accept` and `outcome` are JSON.
CREATE TABLE tasks (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    project    INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    approval   INTEGER NOT NULL REFERENCES approvals(id),
    name       TEXT NOT NULL,
    goal       TEXT NOT NULL,
    expected   TEXT NOT NULL,
    files      TEXT NOT NULL,
    accept     TEXT NOT NULL,
    given_by   INTEGER,
    session    INTEGER NOT NULL,
    account    TEXT NOT NULL,
    own_copy   INTEGER NOT NULL,
    position   INTEGER NOT NULL,
    state      TEXT NOT NULL DEFAULT 'queued',
    handed     INTEGER NOT NULL DEFAULT 0,
    aside      INTEGER NOT NULL DEFAULT 0,
    attempt    INTEGER NOT NULL DEFAULT 0,
    question   TEXT,
    cause      TEXT,
    note       TEXT,
    outcome    TEXT,
    checked_by TEXT,
    changed_at INTEGER NOT NULL
) STRICT;
CREATE INDEX tasks_by_state ON tasks(state);
CREATE INDEX tasks_by_project ON tasks(project);
CREATE TABLE depends (
    task    INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    on_task INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    PRIMARY KEY (task, on_task)
) STRICT, WITHOUT ROWID;
CREATE TABLE settings (
    only_row INTEGER PRIMARY KEY CHECK (only_row = 1),
    limits   TEXT NOT NULL
) STRICT;
PRAGMA user_version = 1;
INSERT INTO projects (id, folder, lead) VALUES (1, 'C:\Проекти\1', 10);
INSERT INTO approvals (id, key) VALUES (1, 'стар');
INSERT INTO tasks (project, approval, name, goal, expected, files, accept, session, account, own_copy, position, state, attempt, question, outcome, checked_by, changed_at) VALUES
    (1, 1, 'Каталог', 'Цел', 'Списък', '[]', '["Минава"]', 101, 'a', 0, 1, 'done', 1, NULL, '{"text":"т","files":[],"proofs":[{"accept":0,"text":"да"}]}', 'person', 1),
    (1, 1, 'Класиране', 'Цел', 'Списък', '["src"]', '["Минава"]', 102, 'a', 0, 2, 'waiting', 1, 'Кой номер?', NULL, NULL, 2),
    (1, 1, 'Проверка', 'Цел', 'Списък', '[]', '["Минава"]', 103, 'a', 0, 3, 'queued', 0, NULL, NULL, NULL, 3);
INSERT INTO depends (task, on_task) VALUES (3, 2);
