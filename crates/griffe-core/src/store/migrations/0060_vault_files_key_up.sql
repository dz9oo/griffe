-- Clé des fichiers qui accompagnent le coffre : justificatifs chiffrés (`<coffre>.receipts/`) et
-- miroir de la boîte. Une seule ligne, écrite par le passage v2 → v3 (premier changement de
-- phrase de passe d'un coffre v1/v2) : la clé de la base y change, celle de ces fichiers non. Sans
-- ligne, ces fichiers suivent la clé de la base (coffre né en v3, coffre v1/v2 jamais changé).
-- La valeur ne vit que dans la base chiffrée.
CREATE TABLE vault_files_key (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    key BLOB NOT NULL CHECK (length(key) = 32)
);
