-- Identity core: roles lookup and the users identity hub.

CREATE TABLE roles (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code VARCHAR(32) NOT NULL,
    label VARCHAR(50) NOT NULL,
    description TEXT,

    deleted BOOLEAN NOT NULL DEFAULT false,
    created_by VARCHAR(100) NOT NULL DEFAULT 'system',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    modified_by VARCHAR(100),
    modified_at TIMESTAMPTZ,
    deleted_by VARCHAR(100),
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX uq_roles_code ON roles (code) WHERE deleted = false;

CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    role_id UUID NOT NULL,
    email VARCHAR(255),
    phone VARCHAR(32),
    password VARCHAR(255),
    active BOOLEAN NOT NULL DEFAULT true,

    deleted BOOLEAN NOT NULL DEFAULT false,
    created_by VARCHAR(100) NOT NULL DEFAULT 'system',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    modified_by VARCHAR(100),
    modified_at TIMESTAMPTZ,
    deleted_by VARCHAR(100),
    deleted_at TIMESTAMPTZ,

    CONSTRAINT fk_users_role_id
        FOREIGN KEY (role_id) REFERENCES roles (id)
        ON UPDATE CASCADE ON DELETE RESTRICT
);

CREATE UNIQUE INDEX uq_users_email ON users (email)
    WHERE deleted = false AND email IS NOT NULL;
CREATE UNIQUE INDEX uq_users_phone ON users (phone)
    WHERE deleted = false AND phone IS NOT NULL;
CREATE INDEX idx_users_role_id ON users (role_id);
CREATE INDEX idx_users_id_active ON users (id) WHERE deleted = false;
