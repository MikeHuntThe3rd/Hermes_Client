CREATE TABLE guild_members (
  guild_id TEXT NOT NULL REFERENCES guilds(id) ON DELETE CASCADE,
  member_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  "rank" TEXT NOT NULL CHECK (rank IN ('User', 'Admin', 'Owner')),
  PRIMARY KEY (guild_id, member_id)
);
