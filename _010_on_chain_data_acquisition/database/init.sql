-- blocks table 
CREATE TABLE IF NOT EXISTS blocks (
     -- id BIGSERIAL PRIMARY KEY,
     chain_id BIGINT NOT NULL,
     height BIGINT NOT NULL,
     bhash BYTEA NOT NULL,
     parent_hash BYTEA NOT NULL,
     timestamp TIMESTAMPTZ NOT NULL,
     
     canonical BOOLEAN NOT NULL DEFAULT FALSE,
     state_root BYTEA,
     transactions_root BYTEA,
     receipts_root BYTEA,
     
     transaction_count BIGINT, 
     gas_limit BIGINT,
     gas_used BIGINT,
     base_fee_per_gas NUMERIC(78, 0),
     
     block_size NUMERIC(78, 0),

     inserted_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
     
     PRIMARY KEY (chain_id, hash),
);

CREATE INDEX IF NOT EXISTS idx_blocks_chain_height ON blocks (chain_id, height) WHERE canonical = TRUE;
CREATE INDEX IF NOT EXISTS idx_blocks_chain_parent ON blocks (chain_id, parent_hash);

-- logs table
CREATE TABLE IF NOT EXISTS logs (
     -- id BIGSERIAL PRIMARY KEY,
     -- block_id BIGINT NOT NULL,
     -- CONSTRAINT fk_blocks FOREIGN KEY (block_id) REFERENCES blocks(id),
     chain_id BIGINT NOT NULL,
     block_hash BYTEA NOT NULL,

     transaction_hash BYTEA NOT NULL,
     transaction_index BIGINT NOT NULL,
     log_index BIGINT NOT NULL,

     log_address BYTEA NOT NULL,
     log_data BYTEA NOT NULL,
     log_topics BYTEA[] NOT NULL,

     PRIMARY KEY (chain_id, block_hash, log_index),

     FOREIGN KEY (chain_id, block_hash)
          REFERENCES blocks (chain_id, bhash) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_logs_transaction_hash ON logs (transaction_hash);
CREATE INDEX IF NOT EXISTS idx_logs_address ON logs (log_address);

CREATE TYPE account_type_enum AS ENUM ('ASSET', 'LIABILITY', 'REVENUE', 'EXTERNAL_SINK', 'WALLET', 'POOL', 'MINT_BURN');
-- accounts
CREATE TABLE IF NOT EXISTS accounts (
     account_id BIGSERIAL PRIMARY KEY,
     chain_id BIGINT NOT NULL,
     account_type account_type_enum DEFAULT 'WALLET', 
     owner_address BYTEA NOT NULL,
     asset_address BYTEA NOT NULL,

     UNIQUE (chain_id, account_type, owner_address, asset_address)
);

-- journal_entries
CREATE TABLE IF NOT EXISTS journal_entries (
     journal_id BIGSERIAL PRIMARY KEY,
     chain_id BIGINT NOT NULL,
     block_hash BYTEA NOT NULL,

     transaction_hash BYTEA NOT NULL,
     log_index BIGINT NOT NULL,
     event_type VARCHAR,

     created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

     UNIQUE (chain_id, block_hash, log_index),

     FOREIGN KEY (chain_id, block_hash, log_index)
          REFERENCES logs (chain_id, block_hash, log_index) ON DELETE CASCADE
);

-- postings 
CREATE TABLE IF NOT EXISTS postings (
     posting_id BIGSERIAL PRIMARY KEY, 
     journal_entry_id BIGINT NOT NULL,
     account_id BIGINT NOT NULL,
     asset_address BYTEA NOT NULL, 
     amount NUMERIC(78, 0) NOT NULL, 

     FOREIGN KEY (journal_entry_id) REFERENCES journal_entries (journal_id) ON DELETE CASCADE,
     FOREIGN KEY (account_id) REFERENCES accounts (account_id),
     CHECK (amount <> 0)
);


