-- Manual rollback for 0008_widen_user_address.sql.
-- Fails if any stored address is longer than 255 characters.
ALTER TABLE dues_payments ALTER COLUMN user_address TYPE VARCHAR(255);
ALTER TABLE pickup_requests ALTER COLUMN user_address TYPE VARCHAR(255);
