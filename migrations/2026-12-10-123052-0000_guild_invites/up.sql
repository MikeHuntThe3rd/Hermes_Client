CREATE TABLE guild_invites (
  id TEXT PRIMARY KEY NOT NULL,
  guild_id TEXT NOT NULL REFERENCES guilds(id) ON DELETE CASCADE,
  recipient TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  "rank" TEXT NOT NULL CHECK (rank IN ('User', 'Admin', 'Owner')),
  UNIQUE (guild_id, recipient)
);
