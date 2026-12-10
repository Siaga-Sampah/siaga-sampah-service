-- Operations: additional pickup requests and routine collection scans.

CREATE TABLE pickup_requests (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    area_id UUID NOT NULL,
    user_id UUID NOT NULL,
    user_name VARCHAR(100) NOT NULL,
    user_address VARCHAR(255) NOT NULL,
    event_type VARCHAR(100) NOT NULL,
    pickup_date DATE NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'submitted',
    reviewed_by UUID,
    reviewed_at TIMESTAMPTZ,
    rejection_reason TEXT,
    completed_by UUID,
    completed_at TIMESTAMPTZ,
    notes TEXT,

    deleted BOOLEAN NOT NULL DEFAULT false,
    created_by VARCHAR(100) NOT NULL DEFAULT 'system',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    modified_by VARCHAR(100),
    modified_at TIMESTAMPTZ,
    deleted_by VARCHAR(100),
    deleted_at TIMESTAMPTZ,

    CONSTRAINT fk_pickup_requests_area_id
        FOREIGN KEY (area_id) REFERENCES areas (id)
        ON UPDATE CASCADE ON DELETE RESTRICT,
    CONSTRAINT fk_pickup_requests_user_id
        FOREIGN KEY (user_id) REFERENCES users (id)
        ON UPDATE CASCADE ON DELETE RESTRICT,
    CONSTRAINT fk_pickup_requests_reviewed_by
        FOREIGN KEY (reviewed_by) REFERENCES users (id)
        ON UPDATE CASCADE ON DELETE SET NULL,
    CONSTRAINT fk_pickup_requests_completed_by
        FOREIGN KEY (completed_by) REFERENCES users (id)
        ON UPDATE CASCADE ON DELETE SET NULL,
    CONSTRAINT ck_pickup_requests_status
        CHECK (status IN ('submitted', 'scheduled', 'completed', 'rejected'))
);

-- Quota check (max 5 per Area per date) and Leader Today/Future listing.
CREATE INDEX idx_pickup_requests_area_date ON pickup_requests (area_id, pickup_date);
CREATE INDEX idx_pickup_requests_area_status_date
    ON pickup_requests (area_id, status, pickup_date);
CREATE INDEX idx_pickup_requests_user_id ON pickup_requests (user_id);
CREATE INDEX idx_pickup_requests_status ON pickup_requests (status);
CREATE INDEX idx_pickup_requests_reviewed_by ON pickup_requests (reviewed_by);
CREATE INDEX idx_pickup_requests_completed_by ON pickup_requests (completed_by);

CREATE TABLE collection_scans (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    area_id UUID NOT NULL,
    user_id UUID NOT NULL,
    started_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    start_photo_key VARCHAR(255) NOT NULL,
    completed_at TIMESTAMPTZ,
    completion_photo_key VARCHAR(255),
    estimated_volume VARCHAR(20),
    volume_liters INTEGER,
    dominant_category VARCHAR(20),
    status VARCHAR(20) NOT NULL DEFAULT 'in_progress',

    deleted BOOLEAN NOT NULL DEFAULT false,
    created_by VARCHAR(100) NOT NULL DEFAULT 'system',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    modified_by VARCHAR(100),
    modified_at TIMESTAMPTZ,
    deleted_by VARCHAR(100),
    deleted_at TIMESTAMPTZ,

    CONSTRAINT fk_collection_scans_area_id
        FOREIGN KEY (area_id) REFERENCES areas (id)
        ON UPDATE CASCADE ON DELETE RESTRICT,
    CONSTRAINT fk_collection_scans_user_id
        FOREIGN KEY (user_id) REFERENCES users (id)
        ON UPDATE CASCADE ON DELETE RESTRICT,
    CONSTRAINT ck_collection_scans_status
        CHECK (status IN ('in_progress', 'completed')),
    CONSTRAINT ck_collection_scans_estimated_volume
        CHECK (estimated_volume IN ('small', 'medium', 'large', 'extra_large')),
    CONSTRAINT ck_collection_scans_dominant_category
        CHECK (dominant_category IN ('organic', 'inorganic', 'mixed')),
    CONSTRAINT ck_collection_scans_volume_liters CHECK (volume_liters > 0)
);

CREATE INDEX idx_collection_scans_area_started
    ON collection_scans (area_id, started_at DESC);
CREATE INDEX idx_collection_scans_user_started
    ON collection_scans (user_id, started_at DESC);
CREATE INDEX idx_collection_scans_status ON collection_scans (status);

-- Business rule: at most one in-progress scan per (user_id, area_id).
CREATE UNIQUE INDEX uq_collection_scans_in_progress
    ON collection_scans (user_id, area_id)
    WHERE status = 'in_progress' AND deleted = false;
