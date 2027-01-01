CREATE TABLE locomotives (
    id        INTEGER PRIMARY KEY NOT NULL CHECK (id > 0),
    address   INTEGER NOT NULL UNIQUE CHECK (address BETWEEN 1 AND 10239),
    name      TEXT    NOT NULL CHECK (trim(name) <> ''),
    position  INTEGER NOT NULL,
    symbol    TEXT    NOT NULL,
    top_speed INTEGER NOT NULL CHECK (top_speed > 0)
) STRICT;

-- The coaches and the wagons behind a locomotive, in order.
CREATE TABLE locomotive_cars (
    locomotive_id INTEGER NOT NULL REFERENCES locomotives (id) ON DELETE CASCADE,
    position      INTEGER NOT NULL,
    symbol        TEXT    NOT NULL,
    PRIMARY KEY (locomotive_id, position)
) STRICT;

-- Two accessories can have the same address: the application shows it as something to correct.
CREATE TABLE signals (
    id       INTEGER PRIMARY KEY NOT NULL CHECK (id > 0),
    address  INTEGER CHECK (address BETWEEN 1 AND 2044),
    name     TEXT    NOT NULL CHECK (trim(name) <> ''),
    polarity TEXT    NOT NULL CHECK (polarity IN ('normal', 'inverted'))
) STRICT;

CREATE TABLE turnouts (
    id       INTEGER PRIMARY KEY NOT NULL CHECK (id > 0),
    address  INTEGER CHECK (address BETWEEN 1 AND 2044),
    name     TEXT    NOT NULL CHECK (trim(name) <> ''),
    polarity TEXT    NOT NULL CHECK (polarity IN ('normal', 'inverted'))
) STRICT;
