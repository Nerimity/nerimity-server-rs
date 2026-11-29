CREATE VIEW basic_public_users AS
SELECT
	u.id,
	to_jsonb(u) || jsonb_build_object(
		'profile', (
			SELECT to_jsonb(p) - 'bio'
			FROM user_profiles p
			WHERE p."userId" = u.id
		)
	) AS data
FROM users u;




CREATE VIEW full_public_users AS
SELECT
	u.id,
	to_jsonb(u) || jsonb_build_object(
		'profile', (
			SELECT to_jsonb(p)
			FROM user_profiles p
			WHERE p."userId" = u.id
		)
	) AS data
FROM users u;