-- Staff who sign in with their BF-HRM account. BF-HRM decides their role and when their sessions end.
ALTER TABLE users
    ADD COLUMN IF NOT EXISTS hrm_employee_id UUID UNIQUE,
    ADD COLUMN IF NOT EXISTS hrm_session_version INTEGER NOT NULL DEFAULT 0;
