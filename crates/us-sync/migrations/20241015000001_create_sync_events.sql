-- Create sync_event table for CRDT event store
CREATE TABLE IF NOT EXISTS sync_events (
  -- Event identity
  id          UUID PRIMARY KEY,
  record_id   UUID NOT NULL,
  record_type TEXT NOT NULL,
  operation   TEXT NOT NULL,

  -- CRDT metadata
  vclock      JSONB NOT NULL,
  device_id   TEXT NOT NULL,

  -- Event data
  payload     BYTEA NOT NULL,
  timestamp   TIMESTAMPTZ NOT NULL,

  -- Audit
  created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Indexes for query performance
CREATE INDEX idx_sync_events_record_id ON sync_events(record_id);
CREATE INDEX idx_sync_events_device_id ON sync_events(device_id);
CREATE INDEX idx_sync_events_timestamp ON sync_events(timestamp);
CREATE INDEX idx_sync_events_vclock ON sync_events USING GIN(vclock);

-- Comments
COMMENT ON TABLE sync_events IS 'CRDT event store for sync service';
COMMENT ON COLUMN sync_events.vclock IS 'Vector clock for causality tracking';
COMMENT ON COLUMN sync_events.payload IS 'Encrypted event payload'; 