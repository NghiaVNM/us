-- Create sync_state table for tracking device sync state
CREATE TABLE IF NOT EXISTS sync_state (
  device_id   TEXT PRIMARY KEY,
  vclock      JSONB NOT NULL,
  last_sync   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Index for query performance
CREATE INDEX idx_sync_state_last_sync ON sync_state(last_sync);

-- Comments
COMMENT ON TABLE sync_state IS 'Device sync state tracking';
COMMENT ON COLUMN sync_state.vclock IS 'Latest vector clock for device';