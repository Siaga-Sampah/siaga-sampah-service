-- Role profiles. Each profile is 1:1 with users; business tables reference users.id.
-- Leader/Collector/Resident profiles carry the login QR issued to that role.

CREATE TABLE user_admins (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL,
    name VARCHAR(100),
    photo_key VARCHAR(255),

    deleted BOOLEAN NOT NULL DEFAULT false,
    created_by VARCHAR(100) NOT NULL DEFAULT 'system',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    modified_by VARCHAR(100),
    modified_at TIMESTAMPTZ,
    deleted_by VARCHAR(100),
    deleted_at TIMESTAMPTZ,

    CONSTRAINT fk_user_admins_user_id
        FOREIGN KEY (user_id) REFERENCES users (id)
        ON UPDATE CASCADE ON DELETE RESTRICT
);

CREATE UNIQUE INDEX uq_user_admins_user_id ON user_admins (user_id) WHERE deleted = false;

CREATE TABLE user_leaders (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL,
    area_id UUID NOT NULL,
    login_qr_id UUID NOT NULL,
    name VARCHAR(100),
    photo_key VARCHAR(255),

    deleted BOOLEAN NOT NULL DEFAULT false,
    created_by VARCHAR(100) NOT NULL DEFAULT 'system',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    modified_by VARCHAR(100),
    modified_at TIMESTAMPTZ,
    deleted_by VARCHAR(100),
    deleted_at TIMESTAMPTZ,

    CONSTRAINT fk_user_leaders_user_id
        FOREIGN KEY (user_id) REFERENCES users (id)
        ON UPDATE CASCADE ON DELETE RESTRICT,
    CONSTRAINT fk_user_leaders_area_id
        FOREIGN KEY (area_id) REFERENCES areas (id)
        ON UPDATE CASCADE ON DELETE RESTRICT
);

CREATE UNIQUE INDEX uq_user_leaders_user_id ON user_leaders (user_id) WHERE deleted = false;
CREATE UNIQUE INDEX uq_user_leaders_login_qr_id
    ON user_leaders (login_qr_id) WHERE deleted = false;
CREATE UNIQUE INDEX uq_user_leaders_user_area
    ON user_leaders (user_id, area_id) WHERE deleted = false;
CREATE INDEX idx_user_leaders_area_id ON user_leaders (area_id);

CREATE TABLE user_residents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL,
    area_id UUID NOT NULL,
    login_qr_id UUID NOT NULL,
    name VARCHAR(100),
    photo_key VARCHAR(255),
    address TEXT,
    family_count SMALLINT NOT NULL DEFAULT 0,

    deleted BOOLEAN NOT NULL DEFAULT false,
    created_by VARCHAR(100) NOT NULL DEFAULT 'system',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    modified_by VARCHAR(100),
    modified_at TIMESTAMPTZ,
    deleted_by VARCHAR(100),
    deleted_at TIMESTAMPTZ,

    CONSTRAINT fk_user_residents_user_id
        FOREIGN KEY (user_id) REFERENCES users (id)
        ON UPDATE CASCADE ON DELETE RESTRICT,
    CONSTRAINT fk_user_residents_area_id
        FOREIGN KEY (area_id) REFERENCES areas (id)
        ON UPDATE CASCADE ON DELETE RESTRICT,
    CONSTRAINT ck_user_residents_family_count CHECK (family_count >= 0)
);

CREATE UNIQUE INDEX uq_user_residents_user_id ON user_residents (user_id) WHERE deleted = false;
CREATE UNIQUE INDEX uq_user_residents_login_qr_id
    ON user_residents (login_qr_id) WHERE deleted = false;
CREATE INDEX idx_user_residents_area_id ON user_residents (area_id);

CREATE TABLE user_collectors (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL,
    area_id UUID NOT NULL,
    login_qr_id UUID NOT NULL,
    name VARCHAR(100),
    photo_key VARCHAR(255),

    deleted BOOLEAN NOT NULL DEFAULT false,
    created_by VARCHAR(100) NOT NULL DEFAULT 'system',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    modified_by VARCHAR(100),
    modified_at TIMESTAMPTZ,
    deleted_by VARCHAR(100),
    deleted_at TIMESTAMPTZ,

    CONSTRAINT fk_user_collectors_user_id
        FOREIGN KEY (user_id) REFERENCES users (id)
        ON UPDATE CASCADE ON DELETE RESTRICT,
    CONSTRAINT fk_user_collectors_area_id
        FOREIGN KEY (area_id) REFERENCES areas (id)
        ON UPDATE CASCADE ON DELETE RESTRICT
);

CREATE UNIQUE INDEX uq_user_collectors_user_id ON user_collectors (user_id) WHERE deleted = false;
CREATE UNIQUE INDEX uq_user_collectors_login_qr_id
    ON user_collectors (login_qr_id) WHERE deleted = false;
CREATE INDEX idx_user_collectors_area_id ON user_collectors (area_id);
