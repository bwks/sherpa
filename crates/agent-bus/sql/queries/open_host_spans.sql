-- Open tool-call spans of one host session, oldest first, for resuming positional tool results.
SELECT id
FROM host_span
WHERE session = ?1 AND end_ms IS NULL AND kind IN ('work', 'testing', 'excluded')
ORDER BY start_ms, id
