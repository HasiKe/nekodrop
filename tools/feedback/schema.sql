-- Dedicated nekodrop-feedback database. Private fields contain AES-GCM envelopes.
CREATE TABLE IF NOT EXISTS reports (
 id TEXT PRIMARY KEY, lookup TEXT NOT NULL, created INTEGER NOT NULL, updated INTEGER NOT NULL,
 version TEXT NOT NULL, state TEXT NOT NULL, label TEXT NOT NULL, payload TEXT NOT NULL,
 folder TEXT NOT NULL, images INTEGER NOT NULL, revision INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS reports_time ON reports(created DESC,id);
CREATE TABLE IF NOT EXISTS progress (
 report TEXT NOT NULL REFERENCES reports(id) ON DELETE CASCADE,
 revision INTEGER NOT NULL, stamp INTEGER NOT NULL, state TEXT NOT NULL,
 message TEXT NOT NULL, actor TEXT NOT NULL, PRIMARY KEY(report,revision)
);
CREATE TABLE IF NOT EXISTS admins(player TEXT PRIMARY KEY, github_id TEXT UNIQUE NOT NULL, login TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS tokens(player TEXT PRIMARY KEY, fingerprint TEXT UNIQUE NOT NULL, expires INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS quotas(bucket TEXT PRIMARY KEY, expires INTEGER NOT NULL, hits INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS quota_expiry ON quotas(expires);
