CREATE TABLE IF NOT EXISTS parties (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL,
    party_type VARCHAR(50) NOT NULL DEFAULT 'SUPPLIER',
    current_balance DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    user_id VARCHAR(255) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_parties_user_id ON parties (user_id);

CREATE TABLE IF NOT EXISTS material_purchases (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    date VARCHAR(50) NOT NULL,
    material_name VARCHAR(255) NOT NULL,
    party_name VARCHAR(255) NOT NULL,
    party_id UUID REFERENCES parties (id) ON DELETE SET NULL,
    quantity_kg DOUBLE PRECISION NOT NULL,
    unit VARCHAR(16) NOT NULL DEFAULT 'kg',
    rate_per_kg DOUBLE PRECISION NOT NULL,
    total_amount DOUBLE PRECISION NOT NULL,
    advance_paid DOUBLE PRECISION NOT NULL,
    status VARCHAR(50) NOT NULL,
    balance DOUBLE PRECISION NOT NULL,
    user_id VARCHAR(255) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_material_purchases_user_id ON material_purchases (user_id);
