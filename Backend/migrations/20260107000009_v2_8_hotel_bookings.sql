-- Bookings made here at BFhotel. The hotel owns each booking; this keeps who made it and the last known state.
CREATE TABLE hotel_bookings (
    -- Also the reference sent to BFhotel, so asking twice never books twice
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    -- SENDING until BFhotel answers, FAILED when it never received the booking, then BFhotel's own status
    status VARCHAR(20) NOT NULL DEFAULT 'SENDING',
    check_in_date DATE NOT NULL,
    check_out_date DATE NOT NULL,
    -- The booking as BFhotel last described it
    reservation JSONB,
    sent_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_hotel_booking_dates CHECK (check_out_date > check_in_date)
);

CREATE INDEX idx_hotel_bookings_user ON hotel_bookings (user_id, created_at DESC);
CREATE INDEX idx_hotel_bookings_sending ON hotel_bookings (sent_at) WHERE status = 'SENDING';
