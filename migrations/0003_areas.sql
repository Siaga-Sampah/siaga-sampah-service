-- Neighborhood areas (RT) and their operational QR identity.

CREATE TABLE areas (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    area_qr_id UUID NOT NULL,
    rt_no VARCHAR(10) NOT NULL,
    rw_no VARCHAR(10) NOT NULL,
    sub_district VARCHAR(100) NOT NULL,
    district VARCHAR(100) NOT NULL,
    city VARCHAR(100) NOT NULL,
    active BOOLEAN NOT NULL DEFAULT true,

    deleted BOOLEAN NOT NULL DEFAULT false,
    created_by VARCHAR(100) NOT NULL DEFAULT 'system',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    modified_by VARCHAR(100),
    modified_at TIMESTAMPTZ,
    deleted_by VARCHAR(100),
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX uq_areas_area_qr_id ON areas (area_qr_id) WHERE deleted = false;
CREATE UNIQUE INDEX uq_areas_address
    ON areas (rt_no, rw_no, sub_district, district, city)
    WHERE deleted = false;
CREATE INDEX idx_areas_active ON areas (active);
