-- Add user_id to scope sync events per owning identity (multi-tenant isolation).
-- NOTE (dev only): existing rows have no owner. Run `TRUNCATE TABLE sync_events;`
-- before applying this migration if you have test data from earlier milestones.

ALTER TABLE sync_events ADD COLUMN user_id UUID NOT NULL;

CREATE INDEX idx_sync_events_user_id ON sync_events(user_id);
CREATE INDEX idx_sync_events_user_device ON sync_events(user_id, device_id);

COMMENT ON COLUMN sync_events.user_id IS 'Owning Kratos identity ID; all queries must be scoped by this column';