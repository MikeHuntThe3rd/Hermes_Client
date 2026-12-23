CREATE TABLE users (
  user_id TEXT NOT NULL,
  device_id TEXT NOT NULL,
  nickname TEXT NOT NULL,
  pfp TEXT DEFAULT NULL,
  PRIMARY KEY (user_id, device_id)
);
