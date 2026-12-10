-- Fixed role lookup rows. Stable UUIDs make seeds deterministic across environments.
INSERT INTO roles (id, code, label, description)
VALUES
    ('00000000-0000-4000-8000-000000000001', 'admin', 'Administrator',
     'Creates RT areas, issues login QRs and monitors cross-RT operations.'),
    ('00000000-0000-4000-8000-000000000002', 'leader', 'Ketua RT',
     'Manages residents, pickups, dues and cash handovers in one RT.'),
    ('00000000-0000-4000-8000-000000000003', 'resident', 'Warga',
     'Submits pickup requests and cash dues.'),
    ('00000000-0000-4000-8000-000000000004', 'collector', 'Petugas Sampah',
     'Runs collection scans and confirms cash deposits.')
ON CONFLICT DO NOTHING;
