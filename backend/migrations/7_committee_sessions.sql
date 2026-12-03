CREATE TABLE committee_sessions
(
    id               INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    number           INTEGER                           NOT NULL,
    election_id      INTEGER                           NOT NULL,
    location         TEXT                              NOT NULL,
    start_date_time  TEXT                              ,
    status           TEXT                              NOT NULL DEFAULT 'created',

    FOREIGN KEY (election_id) REFERENCES elections (id),
    UNIQUE(election_id, number)
) STRICT;
