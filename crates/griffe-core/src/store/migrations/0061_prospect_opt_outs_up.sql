-- Liste d'opposition à la prospection (LOT-02, ADR-0007). Une personne qui s'oppose n'est plus
-- sollicitée, même si sa fiche est effacée. La table ne garde que l'empreinte à clé de l'adresse
-- normalisée (HMAC-SHA256), jamais l'adresse en clair, ni lien vers une fiche, ni note libre.
-- La clé d'empreinte est un secret aléatoire de 32 octets rangé dans la base chiffrée : elle
-- voyage avec les pages du coffre (changement de phrase de passe, montée de format, sauvegarde,
-- restauration) au lieu de dépendre de la clé du coffre, qui change au passage v2 → v3.
-- Le secret est tiré par le programme à l'ouverture, pas par la migration.
CREATE TABLE vault_secrets (
    name TEXT PRIMARY KEY,
    secret BLOB NOT NULL CHECK (length(secret) = 32),
    created_at TEXT NOT NULL
);

CREATE TABLE prospect_opt_outs (
    address_tag BLOB PRIMARY KEY CHECK (length(address_tag) = 32),
    source TEXT NOT NULL CHECK (source IN ('human', 'reply')),
    recorded_at TEXT NOT NULL
);
