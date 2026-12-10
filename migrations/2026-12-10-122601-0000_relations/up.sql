CREATE TABLE relations (
  relating_user TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  related_user TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  state TEXT NOT NULL CHECK (state IN ('Friends', 'Pending', 'Blocked')),
  PRIMARY KEY (relating_user, related_user),
  CONSTRAINT friend_equality CHECK (relating_user != related_user)
);
