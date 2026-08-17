-- Unix epoch milliseconds of the last removal or restore made on the web.
-- 0 means the row was never changed there.
ALTER TABLE history ADD COLUMN web_changed_at BIGINT NOT NULL DEFAULT 0;
ALTER TABLE favourites ADD COLUMN web_changed_at BIGINT NOT NULL DEFAULT 0;
ALTER TABLE categories ADD COLUMN web_changed_at BIGINT NOT NULL DEFAULT 0;
