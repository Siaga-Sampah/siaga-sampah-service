-- Rollback for 0002_roles_and_users.sql.
-- Fails if other tables still reference these rows (drop dependants first).
DROP TABLE IF EXISTS users;
DROP TABLE IF EXISTS roles;
