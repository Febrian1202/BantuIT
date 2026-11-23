SELECT
    id,
    asset_tag,
    name,
    category,
    brand,
    model,
    serial_number,
    purchase_date,
    status AS "status: AssetStatus",
    notes,
    created_at,
    updated_at,
    deleted_at
FROM assets
WHERE id = $1 AND deleted_at IS NULL;
