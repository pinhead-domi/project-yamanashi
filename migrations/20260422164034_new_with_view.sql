CREATE TYPE wine_color AS ENUM ('red', 'white');

CREATE TABLE actor (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    display_name VARCHAR(255) NOT NULL,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE TABLE variety (
    id SERIAL PRIMARY KEY,
    name VARCHAR(100) NOT NULL UNIQUE,
    color wine_color NOT NULL
);

-- Winery 'is-an' Actor
CREATE TABLE winery (
    id UUID PRIMARY KEY REFERENCES actor(id) ON DELETE CASCADE,
    location VARCHAR(255)
);

CREATE TABLE wine (
    id SERIAL PRIMARY KEY,
    producer UUID NOT NULL REFERENCES winery(id),
    variety_id INTEGER NOT NULL REFERENCES variety(id),
    name VARCHAR(255) NOT NULL,
    vintage INTEGER NOT NULL,
    UNIQUE(name, producer, vintage)
);

CREATE TABLE transaction (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    actor_from UUID REFERENCES actor(id),
    actor_to UUID REFERENCES actor(id),
    wine_id INTEGER NOT NULL REFERENCES wine(id),
    quantity INTEGER NOT NULL CHECK (quantity > 0),
    transferred_at TIMESTAMPTZ DEFAULT NOW(),
    
    CONSTRAINT internal_movement CHECK (actor_from IS NOT NULL OR actor_to IS NOT NULL)
);

CREATE VIEW inventory_view AS
SELECT 
    actor_id,
    wine_id,
    SUM(quantity_change) AS total
FROM (
    SELECT actor_to AS actor_id, wine_id, quantity AS quantity_change
    FROM transaction
    WHERE actor_to IS NOT NULL

    UNION ALL

    SELECT actor_from AS actor_id, wine_id, -quantity AS quantity_change
    FROM transaction
    WHERE actor_from IS NOT NULL
) AS ledger
GROUP BY actor_id, wine_id;