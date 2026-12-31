-- BF-property v2.7: listings are reviewed before they go public, and accounts have five roles

-- 1. Five roles: member (user), agent, agency owner, moderator, admin
ALTER TABLE users DROP CONSTRAINT IF EXISTS users_role_check;
ALTER TABLE users ADD CONSTRAINT users_role_check
    CHECK (role IN ('user', 'agent', 'agency_owner', 'moderator', 'admin'));

-- Agents who were verified before keep everything they could do
UPDATE users SET role = 'agent' WHERE role = 'user' AND is_verified_agent = TRUE;

ALTER TABLE users
    ADD COLUMN IF NOT EXISTS suspended_until TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS suspension_reason TEXT;

-- 2. Listing review. Listings that are live today stay live; private ones are reviewed when
-- their owner publishes them.
ALTER TABLE properties
    ADD COLUMN IF NOT EXISTS review_status TEXT NOT NULL DEFAULT 'approved'
        CHECK (review_status IN ('pending', 'approved', 'rejected')),
    ADD COLUMN IF NOT EXISTS review_note TEXT,
    ADD COLUMN IF NOT EXISTS reviewed_by UUID REFERENCES users(id) ON DELETE SET NULL,
    ADD COLUMN IF NOT EXISTS reviewed_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS submitted_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    -- Alerts for saved searches go out once, the first time a listing becomes public
    ADD COLUMN IF NOT EXISTS announced_at TIMESTAMPTZ;

-- Without the trigger, so that this does not look like an edit of every listing
ALTER TABLE properties DISABLE TRIGGER trg_properties_updated_at;
UPDATE properties SET submitted_at = created_at,
    announced_at = CASE WHEN status <> 4 THEN created_at END,
    review_status = CASE WHEN status = 4 THEN 'pending' ELSE 'approved' END;
ALTER TABLE properties ENABLE TRIGGER trg_properties_updated_at;
ALTER TABLE properties ALTER COLUMN review_status SET DEFAULT 'pending';

-- One place that decides whether visitors may see a listing
ALTER TABLE properties
    ADD COLUMN IF NOT EXISTS is_public BOOLEAN
        GENERATED ALWAYS AS (status <> 4 AND review_status = 'approved') STORED;

CREATE INDEX IF NOT EXISTS idx_properties_public_created
    ON properties (created_at DESC) WHERE is_public;
CREATE INDEX IF NOT EXISTS idx_properties_review_queue
    ON properties (submitted_at) WHERE review_status = 'pending';

-- 3. Requests to become an agent or an agency owner
CREATE TABLE IF NOT EXISTS role_applications (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    requested_role TEXT NOT NULL CHECK (requested_role IN ('agent', 'agency_owner')),
    license_no TEXT NOT NULL,
    agency_name TEXT NOT NULL DEFAULT '',
    note TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'approved', 'rejected')),
    admin_note TEXT,
    decided_by UUID REFERENCES users(id) ON DELETE SET NULL,
    decided_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX IF NOT EXISTS uq_role_applications_one_pending
    ON role_applications (user_id) WHERE status = 'pending';

-- 4. Agencies. An agent belongs to one agency at most, and joins only after accepting.
CREATE TABLE IF NOT EXISTS agencies (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL UNIQUE REFERENCES users(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS agency_members (
    agency_id UUID NOT NULL REFERENCES agencies(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    status TEXT NOT NULL DEFAULT 'invited' CHECK (status IN ('invited', 'active')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    joined_at TIMESTAMPTZ,
    PRIMARY KEY (agency_id, user_id)
);

CREATE UNIQUE INDEX IF NOT EXISTS uq_agency_members_one_active
    ON agency_members (user_id) WHERE status = 'active';
