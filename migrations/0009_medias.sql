-- Uploaded media metadata. The object itself lives in object storage; only the key is stored.
CREATE TABLE medias (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    object_key VARCHAR(255) NOT NULL,
    original_name VARCHAR(255),
    content_type VARCHAR(100) NOT NULL,
    size_bytes BIGINT NOT NULL,

    deleted BOOLEAN NOT NULL DEFAULT false,
    created_by VARCHAR(100) NOT NULL DEFAULT 'system',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    modified_by VARCHAR(100),
    modified_at TIMESTAMPTZ,
    deleted_by VARCHAR(100),
    deleted_at TIMESTAMPTZ,

    CONSTRAINT ck_medias_size_bytes CHECK (size_bytes > 0)
);

CREATE UNIQUE INDEX uq_medias_object_key ON medias (object_key) WHERE deleted = false;
CREATE INDEX idx_medias_created_at ON medias (created_at DESC);
