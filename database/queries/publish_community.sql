WITH permitted AS (
    INSERT INTO learningiot_publish_quota (day, total, peers)
    VALUES ($1::text::date, 1, jsonb_build_object($2::text, 1))
    ON CONFLICT (day) DO UPDATE SET
        total = learningiot_publish_quota.total + 1,
        peers = jsonb_set(learningiot_publish_quota.peers, ARRAY[$2::text],
            to_jsonb(COALESCE((learningiot_publish_quota.peers ->> $2::text)::integer, 0) + 1))
    WHERE learningiot_publish_quota.total < 40
      AND COALESCE((learningiot_publish_quota.peers ->> $2::text)::integer, 0) < 5
    RETURNING day
), created AS (
    INSERT INTO learningiot_projects (title, author, board, notes, part_count, wire_count, snapshot)
    SELECT $3, $4, $5, $6, $7, $8, $9::jsonb FROM permitted
    RETURNING id, title, author, board, notes, part_count, wire_count
)
SELECT to_jsonb(created) FROM created;