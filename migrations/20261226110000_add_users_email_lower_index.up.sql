-- Logins ignore the case of the email. Not unique: older versions allowed accounts that
-- differ only by case, and those must keep working.
CREATE INDEX idx_users_email_lower ON users (lower(email));
