-- Owners are asked now and then whether a listing is still available. Every edit counts as an answer.
-- Counting starts on the day of the upgrade, so old listings are not asked about all at once.
ALTER TABLE properties
    ADD COLUMN IF NOT EXISTS confirmed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    -- Set while the question waits for an answer. A private listing with a date here was hidden for want of one.
    ADD COLUMN IF NOT EXISTS asked_at TIMESTAMPTZ;

CREATE INDEX IF NOT EXISTS idx_properties_confirmed
    ON properties (confirmed_at) WHERE is_public AND status IN (1, 2);
