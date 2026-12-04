//! Domaine métier, persistance chiffrée et couche applicative de `Griffe`.
//!
//! `domain` ne fait aucune IO. `store` porte la persistance `SQLCipher`. `app` expose les
//! `Command`/`Query` : c'est l'unique surface que consomment la CLI, le serveur MCP et la GUI.
//!
//! Pour entrer : [`app`] (commandes, exécuteur, audit), [`store`] (coffre et migrations),
//! [`domain`] (types sans IO), puis le module du sujet. Le guide du développeur
//! (`docs/guide/`, `just guide`) donne la carte des modules et les règles métier.

pub mod accounting;
pub mod app;
pub mod billing;
pub mod clients;
pub mod clock;
pub mod closing;
pub mod company;
pub mod day;
pub mod domain;
pub mod dossier_work;
pub mod exchange;
pub mod expenses;
pub mod fec;
pub mod fiscal;
pub mod fiscal_year;
pub mod fixed_assets;
pub mod follow_up;
pub mod forecast;
pub mod journal;
pub mod ledger;
pub mod mail;
pub mod mailbox;
pub mod missions;
pub mod opening_balance;
pub mod papers;
pub mod people;
pub mod prospection;
pub mod quotes;
pub mod receipts;
pub mod reference;
pub mod setup;
pub mod society;
pub mod store;
pub mod vault;
pub mod work_kinds;
