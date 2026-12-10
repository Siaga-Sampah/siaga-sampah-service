-- Rollback for 0004_role_profiles.sql (reverse creation order).
DROP TABLE IF EXISTS user_collectors;
DROP TABLE IF EXISTS user_residents;
DROP TABLE IF EXISTS user_leaders;
DROP TABLE IF EXISTS user_admins;
