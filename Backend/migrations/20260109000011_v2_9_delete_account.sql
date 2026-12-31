-- A deleted account keeps an empty row, because the chats, inquiries and reviews of other people point to it.
ALTER TABLE users ADD COLUMN IF NOT EXISTS deleted_at TIMESTAMPTZ;
