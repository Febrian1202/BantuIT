SELECT EXISTS (
    SELECT 1
    FROM asset_assignments
    WHERE user_id = $1
      AND asset_id = $2
      AND released_at IS NULL
      AND deleted_at IS NULL
) AS "is_belongs!";
