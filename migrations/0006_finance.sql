-- Finance: monthly dues with cash token and Leader -> Collector cash handovers.

CREATE TABLE dues_payments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    area_id UUID NOT NULL,
    user_id UUID NOT NULL,
    user_name VARCHAR(100) NOT NULL,
    user_address VARCHAR(255) NOT NULL,
    period_month SMALLINT NOT NULL,
    period_year SMALLINT NOT NULL,
    amount INTEGER NOT NULL,
    method VARCHAR(20) NOT NULL DEFAULT 'cash',
    status VARCHAR(20) NOT NULL DEFAULT 'unpaid',
    token VARCHAR(20),
    paid_at TIMESTAMPTZ,
    confirmed_by UUID,
    confirmed_at TIMESTAMPTZ,
    rejection_reason TEXT,

    deleted BOOLEAN NOT NULL DEFAULT false,
    created_by VARCHAR(100) NOT NULL DEFAULT 'system',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    modified_by VARCHAR(100),
    modified_at TIMESTAMPTZ,
    deleted_by VARCHAR(100),
    deleted_at TIMESTAMPTZ,

    CONSTRAINT fk_dues_payments_area_id
        FOREIGN KEY (area_id) REFERENCES areas (id)
        ON UPDATE CASCADE ON DELETE RESTRICT,
    CONSTRAINT fk_dues_payments_user_id
        FOREIGN KEY (user_id) REFERENCES users (id)
        ON UPDATE CASCADE ON DELETE RESTRICT,
    CONSTRAINT fk_dues_payments_confirmed_by
        FOREIGN KEY (confirmed_by) REFERENCES users (id)
        ON UPDATE CASCADE ON DELETE SET NULL,
    CONSTRAINT ck_dues_payments_period_month CHECK (period_month BETWEEN 1 AND 12),
    CONSTRAINT ck_dues_payments_period_year CHECK (period_year > 0),
    CONSTRAINT ck_dues_payments_amount CHECK (amount > 0),
    CONSTRAINT ck_dues_payments_method
        CHECK (method IN ('cash', 'bank_transfer', 'qris')),
    CONSTRAINT ck_dues_payments_status
        CHECK (status IN ('unpaid', 'pending', 'paid', 'rejected'))
);

CREATE UNIQUE INDEX uq_dues_payments_token ON dues_payments (token)
    WHERE deleted = false AND token IS NOT NULL;
CREATE UNIQUE INDEX uq_dues_payments_user_period
    ON dues_payments (user_id, period_year, period_month)
    WHERE deleted = false;
CREATE INDEX idx_dues_payments_area_period
    ON dues_payments (area_id, period_year, period_month);
CREATE INDEX idx_dues_payments_status ON dues_payments (status);
CREATE INDEX idx_dues_payments_confirmed_by ON dues_payments (confirmed_by);

CREATE TABLE cash_handovers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    area_id UUID NOT NULL,
    giver_id UUID NOT NULL,
    recipient_id UUID NOT NULL,
    amount INTEGER NOT NULL,
    proof_photo_key VARCHAR(255) NOT NULL,
    status VARCHAR(30) NOT NULL DEFAULT 'waiting_confirmation',
    submitted_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    confirmed_at TIMESTAMPTZ,

    deleted BOOLEAN NOT NULL DEFAULT false,
    created_by VARCHAR(100) NOT NULL DEFAULT 'system',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    modified_by VARCHAR(100),
    modified_at TIMESTAMPTZ,
    deleted_by VARCHAR(100),
    deleted_at TIMESTAMPTZ,

    CONSTRAINT fk_cash_handovers_area_id
        FOREIGN KEY (area_id) REFERENCES areas (id)
        ON UPDATE CASCADE ON DELETE RESTRICT,
    CONSTRAINT fk_cash_handovers_giver_id
        FOREIGN KEY (giver_id) REFERENCES users (id)
        ON UPDATE CASCADE ON DELETE RESTRICT,
    CONSTRAINT fk_cash_handovers_recipient_id
        FOREIGN KEY (recipient_id) REFERENCES users (id)
        ON UPDATE CASCADE ON DELETE RESTRICT,
    CONSTRAINT ck_cash_handovers_amount CHECK (amount > 0),
    CONSTRAINT ck_cash_handovers_status
        CHECK (status IN ('waiting_confirmation', 'confirmed'))
);

CREATE INDEX idx_cash_handovers_recipient_status
    ON cash_handovers (recipient_id, status);
CREATE INDEX idx_cash_handovers_area_submitted
    ON cash_handovers (area_id, submitted_at DESC);
CREATE INDEX idx_cash_handovers_giver_id ON cash_handovers (giver_id);
