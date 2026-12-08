DROP VIEW basic_public_users;
DROP VIEW full_public_users;


CREATE VIEW basic_public_users AS
SELECT
	u.id,
	to_jsonb(u) || jsonb_build_object(
		'profile', (
			SELECT to_jsonb(p) - 'bio' || jsonb_build_object('clan', (
				SELECT to_jsonb(c)
				FROM server_clans c
				WHERE p."clanServerId" = c."serverId"				
			))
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
			SELECT to_jsonb(p) || jsonb_build_object('clan', (
				SELECT to_jsonb(c)
				FROM server_clans c
				WHERE p."clanServerId" = c."serverId"				
			))
			FROM user_profiles p
			WHERE p."userId" = u.id
		)
	) AS data
FROM users u;

