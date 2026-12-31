-- Rental care: once a room is let, its owner keeps the contract, the monthly bills and the repairs here,
-- and the tenant pays and reports from their own account.
CREATE TABLE IF NOT EXISTS rentals (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    -- Absent when the room was never listed here, or the listing was deleted
    property_id UUID REFERENCES properties(id) ON DELETE SET NULL,
    -- Absent until the tenant opens the owner's invitation
    tenant_id UUID REFERENCES users(id) ON DELETE SET NULL,
    room TEXT NOT NULL,
    tenant_name TEXT NOT NULL,
    tenant_phone TEXT NOT NULL DEFAULT '',
    rent INTEGER NOT NULL CHECK (rent > 0),
    deposit INTEGER NOT NULL DEFAULT 0 CHECK (deposit >= 0),
    -- Satang for one unit. Absent when the tenant does not pay this by the owner's meter
    water_rate INTEGER CHECK (water_rate > 0),
    power_rate INTEGER CHECK (power_rate > 0),
    -- The meters on the day the tenant moved in
    water_start INTEGER NOT NULL DEFAULT 0 CHECK (water_start >= 0),
    power_start INTEGER NOT NULL DEFAULT 0 CHECK (power_start >= 0),
    bill_day SMALLINT NOT NULL CHECK (bill_day BETWEEN 1 AND 28),
    days_to_pay SMALLINT NOT NULL CHECK (days_to_pay BETWEEN 1 AND 28),
    promptpay_id TEXT NOT NULL,
    starts_on DATE NOT NULL,
    ends_on DATE CHECK (ends_on > starts_on),
    -- When the next bill is written. It moves on a month each time, so a bill the owner cancelled does not come back
    next_bill_on DATE NOT NULL,
    ending_told BOOLEAN NOT NULL DEFAULT FALSE,
    ended_on DATE,
    deposit_returned INTEGER CHECK (deposit_returned >= 0),
    end_note TEXT,
    invite_hash TEXT UNIQUE,
    invite_until TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_rentals_owner ON rentals (owner_id);
CREATE INDEX IF NOT EXISTS idx_rentals_tenant ON rentals (tenant_id);
CREATE INDEX IF NOT EXISTS idx_rentals_next_bill ON rentals (next_bill_on) WHERE ended_on IS NULL;

CREATE TABLE IF NOT EXISTS rental_bills (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    rental_id UUID NOT NULL REFERENCES rentals(id) ON DELETE CASCADE,
    -- The first day of the month
    month DATE NOT NULL,
    rent INTEGER NOT NULL CHECK (rent >= 0),
    water_from INTEGER,
    water_to INTEGER,
    water_rate INTEGER,
    water_amount INTEGER NOT NULL DEFAULT 0,
    power_from INTEGER,
    power_to INTEGER,
    power_rate INTEGER,
    power_amount INTEGER NOT NULL DEFAULT 0,
    -- [{"label": "ค่าส่วนกลาง", "amount": 300}]. A negative amount is a discount
    extras JSONB NOT NULL DEFAULT '[]'::jsonb,
    total INTEGER NOT NULL CHECK (total > 0),
    -- draft: waits for the meters and only the owner sees it
    status TEXT NOT NULL CHECK (status IN ('draft', 'waiting', 'checking', 'rejected', 'paid', 'cancelled')),
    due_on DATE NOT NULL,
    issued_at TIMESTAMPTZ,
    slip BYTEA,
    slip_hash TEXT,
    slip_at TIMESTAMPTZ,
    note TEXT,
    paid_at TIMESTAMPTZ,
    paid_how TEXT CHECK (paid_how IN ('slip', 'cash', 'transfer')),
    -- 1: told that it is due tomorrow, 2: told that it is late
    reminded SMALLINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX IF NOT EXISTS uq_rental_bills_month ON rental_bills (rental_id, month) WHERE status <> 'cancelled';
CREATE INDEX IF NOT EXISTS idx_rental_bills_open ON rental_bills (due_on) WHERE status IN ('waiting', 'rejected');

-- Contracts and moving-in photos. They hold ID numbers and signatures, so they never go to the public upload folder
CREATE TABLE IF NOT EXISTS rental_files (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    rental_id UUID NOT NULL REFERENCES rentals(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    mime TEXT NOT NULL CHECK (mime IN ('image/jpeg', 'application/pdf')),
    bytes BYTEA NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_rental_files_rental ON rental_files (rental_id);

CREATE TABLE IF NOT EXISTS rental_repairs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    rental_id UUID NOT NULL REFERENCES rentals(id) ON DELETE CASCADE,
    by_owner BOOLEAN NOT NULL,
    title TEXT NOT NULL,
    detail TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'new' CHECK (status IN ('new', 'planned', 'done', 'cancelled')),
    visit_on DATE,
    answer TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_rental_repairs_rental ON rental_repairs (rental_id, created_at DESC);

CREATE TABLE IF NOT EXISTS rental_repair_photos (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    repair_id UUID NOT NULL REFERENCES rental_repairs(id) ON DELETE CASCADE,
    bytes BYTEA NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_rental_repair_photos_repair ON rental_repair_photos (repair_id);
