-- Identify each event by (user_id, device_id, device_counter) so the server can
-- enforce gapless, duplicate-free sequences per device.
-- NOTE: fails if a row's vclock has no counter for its own device, or if the
-- counter exceeds BIGINT. Rows written since M0.14 always satisfy both.

ALTER TABLE sync_events
  ADD COLUMN device_counter BIGINT
  GENERATED ALWAYS AS ((vclock #>> ARRAY['clock', device_id])::bigint) STORED NOT NULL;

CREATE UNIQUE INDEX idx_sync_events_user_device_counter
  ON sync_events (user_id, device_id, device_counter);

-- Event ids are chosen by clients. Scope uniqueness to the owning user so one
-- user's id can never collide with, or silently drop, another user's event.
ALTER TABLE sync_events DROP CONSTRAINT sync_events_pkey;
ALTER TABLE sync_events ADD PRIMARY KEY (user_id, id);