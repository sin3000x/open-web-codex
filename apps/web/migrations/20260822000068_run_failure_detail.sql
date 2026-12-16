ALTER TABLE runs
    ADD COLUMN IF NOT EXISTS failure_detail TEXT
    CHECK (failure_detail IS NULL OR length(failure_detail) <= 1024);
