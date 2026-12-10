-- Manual rollback for 0001_enable_pgcrypto.sql.
-- Run only when no table depends on pgcrypto.
DROP EXTENSION IF EXISTS pgcrypto;
