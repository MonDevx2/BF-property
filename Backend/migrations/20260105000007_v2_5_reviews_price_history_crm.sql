-- BF-property v2.5: Verified Agent Reviews, Property Price History Timeline & Agent CRM Leads

CREATE TABLE IF NOT EXISTS agent_reviews (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    agent_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    reviewer_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    property_id UUID REFERENCES properties(id) ON DELETE SET NULL,
    rating SMALLINT NOT NULL CHECK (rating >= 1 AND rating <= 5),
    comment TEXT NOT NULL DEFAULT '',
    is_verified_interaction BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_agent_reviews_agent_reviewer UNIQUE (agent_id, reviewer_id),
    CONSTRAINT chk_agent_reviews_not_self CHECK (agent_id <> reviewer_id)
);

CREATE INDEX IF NOT EXISTS idx_agent_reviews_agent
    ON agent_reviews (agent_id, created_at DESC);

DROP TRIGGER IF EXISTS trg_agent_reviews_updated_at ON agent_reviews;
CREATE TRIGGER trg_agent_reviews_updated_at
    BEFORE UPDATE ON agent_reviews
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE IF NOT EXISTS property_price_history (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    property_id UUID NOT NULL REFERENCES properties(id) ON DELETE CASCADE,
    price BIGINT NOT NULL CHECK (price > 0),
    note TEXT NOT NULL DEFAULT '',
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_price_history_property
    ON property_price_history (property_id, recorded_at ASC);

CREATE TABLE IF NOT EXISTS agent_leads (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    property_id UUID REFERENCES properties(id) ON DELETE SET NULL,
    contact_user_id UUID REFERENCES users(id) ON DELETE SET NULL,
    chat_room_id UUID REFERENCES chat_rooms(id) ON DELETE SET NULL,
    contact_name VARCHAR(120) NOT NULL,
    contact_phone VARCHAR(40) NOT NULL DEFAULT '',
    contact_email VARCHAR(160) NOT NULL DEFAULT '',
    stage VARCHAR(24) NOT NULL DEFAULT 'new'
        CHECK (stage IN ('new', 'contacted', 'viewing', 'negotiating', 'closed', 'lost')),
    budget BIGINT CHECK (budget IS NULL OR budget >= 0),
    notes TEXT NOT NULL DEFAULT '',
    next_follow_up DATE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_agent_leads_owner_stage
    ON agent_leads (owner_id, stage, updated_at DESC);

DROP TRIGGER IF EXISTS trg_agent_leads_updated_at ON agent_leads;
CREATE TRIGGER trg_agent_leads_updated_at
    BEFORE UPDATE ON agent_leads
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- Backfill initial price history point for existing properties that have none yet
INSERT INTO property_price_history (property_id, price, note, recorded_at)
SELECT p.id, p.price, 'ราคาเริ่มต้นประกาศ', p.created_at
FROM properties p
WHERE p.price > 0
  AND NOT EXISTS (
      SELECT 1 FROM property_price_history h WHERE h.property_id = p.id
  );
