-- Paid boosts: the owner pays by PromptPay and sends the slip, an admin checks it, then the listing moves up.
-- Used only while BOOST_PROMPTPAY_ID and BOOST_PRICE are set. Rows stay when the listing or account is gone,
-- because they are payment records.
CREATE TABLE IF NOT EXISTS boost_orders (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    property_id UUID REFERENCES properties(id) ON DELETE SET NULL,
    owner_id UUID REFERENCES users(id) ON DELETE SET NULL,
    listing_name TEXT NOT NULL,
    amount INTEGER NOT NULL CHECK (amount > 0),
    days SMALLINT NOT NULL CHECK (days > 0),
    status TEXT NOT NULL DEFAULT 'waiting'
        CHECK (status IN ('waiting', 'checking', 'rejected', 'paid', 'cancelled')),
    -- A small JPEG as a data URL, shown to the owner and the admins only
    slip TEXT,
    slip_hash TEXT,
    slip_at TIMESTAMPTZ,
    note TEXT,
    decided_by UUID REFERENCES users(id) ON DELETE SET NULL,
    decided_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX IF NOT EXISTS uq_boost_orders_one_open
    ON boost_orders (property_id) WHERE status IN ('waiting', 'checking', 'rejected');
CREATE INDEX IF NOT EXISTS idx_boost_orders_owner ON boost_orders (owner_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_boost_orders_checking ON boost_orders (slip_at) WHERE status = 'checking';
