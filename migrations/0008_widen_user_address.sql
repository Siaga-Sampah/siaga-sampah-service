-- The ERD declares user_address as varchar (unbounded). Widen the snapshots so
-- a valid Resident address is never truncated or rejected on submit.
ALTER TABLE pickup_requests ALTER COLUMN user_address TYPE TEXT;
ALTER TABLE dues_payments ALTER COLUMN user_address TYPE TEXT;
