-- blockbatch schema. Applied at startup; every statement is idempotent.

-- One row per indexed block. `height` is the position in the active chain.
CREATE TABLE IF NOT EXISTS blocks (
    height      INTEGER PRIMARY KEY,
    hash        TEXT    NOT NULL UNIQUE,
    prev_hash   TEXT    NOT NULL,
    time        BIGINT  NOT NULL,
    tx_count    INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS transactions (
    txid        TEXT    PRIMARY KEY,
    block_height INTEGER NOT NULL REFERENCES blocks(height) ON DELETE CASCADE,
    position    INTEGER NOT NULL
);

-- Outputs created by a transaction. `spent_by_txid` is NULL while the output
-- is unspent: the set of rows where it is NULL is the UTXO set.
CREATE TABLE IF NOT EXISTS outputs (
    txid           TEXT    NOT NULL REFERENCES transactions(txid) ON DELETE CASCADE,
    vout           INTEGER NOT NULL,
    value_sat      BIGINT  NOT NULL,
    script_pubkey  TEXT    NOT NULL,
    address        TEXT,
    spent_by_txid  TEXT,
    PRIMARY KEY (txid, vout)
);

CREATE INDEX IF NOT EXISTS outputs_address_idx ON outputs (address) WHERE spent_by_txid IS NULL;

-- The checkpoint: the last block whose data was fully committed.
-- A single row (id = 1). Updated in the SAME transaction as the data of a batch,
-- so data and checkpoint can never disagree after a crash.
CREATE TABLE IF NOT EXISTS checkpoint (
    id          INTEGER PRIMARY KEY CHECK (id = 1),
    height      INTEGER NOT NULL,
    hash        TEXT    NOT NULL,
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
