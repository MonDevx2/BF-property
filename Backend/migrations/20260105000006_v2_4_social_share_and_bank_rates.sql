-- BF-property v2.4: Social Media Share tracking + Configurable Bank Mortgage Interest Rates

ALTER TABLE properties
    ADD COLUMN IF NOT EXISTS share_count BIGINT NOT NULL DEFAULT 0;

CREATE TABLE IF NOT EXISTS property_shares (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    property_id UUID NOT NULL REFERENCES properties(id) ON DELETE CASCADE,
    user_id UUID REFERENCES users(id) ON DELETE SET NULL,
    channel VARCHAR(32) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_property_shares_property
    ON property_shares (property_id, created_at DESC);

CREATE TABLE IF NOT EXISTS bank_interest_rates (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code VARCHAR(24) NOT NULL UNIQUE,
    name_th VARCHAR(120) NOT NULL,
    name_en VARCHAR(120) NOT NULL,
    brand_color VARCHAR(16) NOT NULL DEFAULT '#1E4598',
    mrr_rate DOUBLE PRECISION NOT NULL,
    promo_rate_3y DOUBLE PRECISION NOT NULL,
    effective_rate DOUBLE PRECISION NOT NULL,
    max_ltv_percent INTEGER NOT NULL DEFAULT 90,
    max_term_years INTEGER NOT NULL DEFAULT 30,
    note_th TEXT NOT NULL DEFAULT '',
    note_en TEXT NOT NULL DEFAULT '',
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_bank_interest_rates_active_sort
    ON bank_interest_rates (is_active, sort_order, code);

DROP TRIGGER IF EXISTS trg_bank_interest_rates_updated_at ON bank_interest_rates;
CREATE TRIGGER trg_bank_interest_rates_updated_at
    BEFORE UPDATE ON bank_interest_rates
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

INSERT INTO bank_interest_rates (
    code, name_th, name_en, brand_color,
    mrr_rate, promo_rate_3y, effective_rate,
    max_ltv_percent, max_term_years, note_th, note_en, is_active, sort_order
) VALUES
(
    'GHB',
    'ธนาคารอาคารสงเคราะห์ (ธอส.)',
    'GH Bank (GHB)',
    '#F97316',
    6.545, 2.90, 4.65, 100, 40,
    'โปรเฉลี่ย 3 ปีแรกคงที่/ลอยตัว อ้างอิง MRR 6.545% (ข้อมูลตัวอย่างปรับแก้ได้โดยแอดมิน)',
    'Indicative 3-year promo rate vs MRR 6.545% (configurable by admin).',
    TRUE, 1
),
(
    'GSB',
    'ธนาคารออมสิน (GSB)',
    'Government Savings Bank (GSB)',
    '#EC4899',
    6.595, 2.95, 4.75, 95, 40,
    'ดอกเบี้ยพิเศษบ้านหลังแรก เฉลี่ย 3 ปีแรก อ้างอิง MRR 6.595% (ปรับแก้ได้โดยแอดมิน)',
    'Indicative first-home 3-year promo vs MRR 6.595% (configurable by admin).',
    TRUE, 2
),
(
    'KTB',
    'ธนาคารกรุงไทย (KTB)',
    'Krungthai Bank (KTB)',
    '#00A6E6',
    7.570, 3.15, 4.95, 95, 40,
    'สินเชื่อบ้านกรุงไทย โปร 3 ปีแรก อ้างอิง MRR 7.570% (ปรับแก้ได้โดยแอดมิน)',
    'Indicative Krungthai 3-year promo vs MRR 7.570% (configurable by admin).',
    TRUE, 3
),
(
    'KBANK',
    'ธนาคารกสิกรไทย (KBank)',
    'Kasikornbank (KBank)',
    '#138F2D',
    7.180, 3.25, 5.10, 90, 30,
    'สินเชื่อบ้านกสิกรไทย อัตราพิเศษ 3 ปีแรก อ้างอิง MRR 7.180% (ปรับแก้ได้โดยแอดมิน)',
    'Indicative KBank 3-year promo vs MRR 7.180% (configurable by admin).',
    TRUE, 4
),
(
    'SCB',
    'ธนาคารไทยพาณิชย์ (SCB)',
    'Siam Commercial Bank (SCB)',
    '#4E2A84',
    7.175, 3.30, 5.15, 90, 30,
    'สินเชื่อบ้าน SCB My Home เฉลี่ย 3 ปีแรก อ้างอิง MRR 7.175% (ปรับแก้ได้โดยแอดมิน)',
    'Indicative SCB My Home 3-year promo vs MRR 7.175% (configurable by admin).',
    TRUE, 5
),
(
    'BBL',
    'ธนาคารกรุงเทพ (BBL)',
    'Bangkok Bank (BBL)',
    '#1E4598',
    7.000, 3.20, 5.05, 90, 35,
    'สินเชื่อบ้านบัวหลวง เฉลี่ย 3 ปีแรก อ้างอิง MRR 7.000% (ปรับแก้ได้โดยแอดมิน)',
    'Indicative Bualuang home loan 3-year promo vs MRR 7.000% (configurable by admin).',
    TRUE, 6
),
(
    'BAY',
    'ธนาคารกรุงศรีอยุธยา (Krungsri)',
    'Bank of Ayudhya (Krungsri)',
    '#D97706',
    7.275, 3.35, 5.20, 90, 30,
    'สินเชื่อบ้านกรุงศรี เฉลี่ย 3 ปีแรก อ้างอิง MRR 7.275% (ปรับแก้ได้โดยแอดมิน)',
    'Indicative Krungsri 3-year promo vs MRR 7.275% (configurable by admin).',
    TRUE, 7
),
(
    'TTB',
    'ธนาคารทหารไทยธนชาต (ttb)',
    'TMBThanachart Bank (ttb)',
    '#0050F0',
    7.705, 3.40, 5.25, 95, 35,
    'สินเชื่อบ้านใหม่/บ้านมือสอง ttb เฉลี่ย 3 ปีแรก อ้างอิง MRR 7.705% (ปรับแก้ได้โดยแอดมิน)',
    'Indicative ttb home loan 3-year promo vs MRR 7.705% (configurable by admin).',
    TRUE, 8
)
ON CONFLICT (code) DO NOTHING;
