-- v2.9: alerts that reach the phone, mail in the reader's language, and a newsletter people confirm

ALTER TABLE users
    ADD COLUMN IF NOT EXISTS locale TEXT NOT NULL DEFAULT 'th' CHECK (locale IN ('th', 'en', 'zh'));

-- Values that the server makes for itself on its first start
CREATE TABLE IF NOT EXISTS app_secrets (
    name TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Every new notification waits here until it was pushed to the person's devices. Old ones do not.
ALTER TABLE notifications ADD COLUMN IF NOT EXISTS push_pending BOOLEAN NOT NULL DEFAULT FALSE;
ALTER TABLE notifications ALTER COLUMN push_pending SET DEFAULT TRUE;
CREATE INDEX IF NOT EXISTS idx_notifications_push_pending ON notifications (created_at) WHERE push_pending;

CREATE OR REPLACE FUNCTION announce_new_notification() RETURNS trigger AS $$
BEGIN
    PERFORM pg_notify('bf_push', '');
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS trg_notifications_push ON notifications;
CREATE TRIGGER trg_notifications_push
    AFTER INSERT ON notifications
    FOR EACH STATEMENT EXECUTE FUNCTION announce_new_notification();

-- Earlier versions registered made-up addresses, which nothing can be sent to
DELETE FROM push_subscriptions
WHERE endpoint_or_token LIKE 'https://bf-property.local/%' OR endpoint_or_token LIKE 'bf-mobile-%';

-- One mail for each run of unread chat messages, for people without push
CREATE TABLE IF NOT EXISTS chat_unread_mails (
    room_id UUID NOT NULL REFERENCES chat_rooms(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    sent_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (room_id, user_id)
);

-- Nobody gets the newsletter before they press the link in the first mail
ALTER TABLE subscriptions
    ADD COLUMN IF NOT EXISTS confirmed_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS locale TEXT NOT NULL DEFAULT 'th' CHECK (locale IN ('th', 'en', 'zh')),
    ADD COLUMN IF NOT EXISTS asked_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS last_issue_at TIMESTAMPTZ;
