-- CREATE EXTENSION IF NOT EXISTS pg_uuidv7;

CREATE TYPE payment_status_enum AS ENUM ('PENDING_INITIALIZATION', 'INITIALIZED', 'FAILED', 'CAPTURED', 'CANCELLED', 'AUTHORIZED');

CREATE TABLE IF NOT EXISTS order_checkout(
    -- id UUID PRIMARY KEY DEFAULT uuid_generate_v7(),
    id UUID PRIMARY KEY NOT NULL,
    consumer_id UUID NOT NULL, 
    seller_id UUID NOT NULL,   
    amount NUMERIC(19,8) NOT NULL CHECK (amount >= 0),
    currency CHAR(3) NOT NULL,
    payment_id UUID, 
    payment_status payment_status_enum DEFAULT 'PENDING_INITIALIZATION' NOT NULL,
    created_at NOT NULL TIMESTAMPTZ DEFAULT NOW(),
    updated_at NOT NULL TIMESTAMPTZ DEFAULT NOW(), 

    UNIQUE (payment_id)
);
