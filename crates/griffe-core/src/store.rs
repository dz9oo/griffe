[... earlier output omitted: 1667 lines, 71370 characters dropped from the start ...]
            .connection()
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(remaining, 0);
    }

    #[test]
    fn opening_a_vault_newer_than_this_binary_returns_schema_too_new() {
        let db_path = temp_db_path("schema-too-new");
        let store = create(&db_path, "s3cret");
        store
            .connection()
            .pragma_update(None, "user_version", 9999)
            .unwrap();
        drop(store);
        let err = open(&db_path, "s3cret").unwrap_err();
        assert!(
            matches!(err, StoreError::SchemaTooNew),
            "attendu SchemaTooNew, obtenu : {err}"
        );
    }

    #[test]
    fn opening_an_older_schema_writes_pre_migrate_backup_then_migrates() {
        let head_path = temp_db_path("pre-migrate-head");
        let head_store = create(&head_path, "s3cret");
        let head: i64 = head_store
            .connection()
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        drop(head_store);
        assert!(
            head > 32,
            "le schéma 32 doit rester un coffre ancien, tête actuelle {head}"
        );

        let db_path = temp_db_path("pre-migrate-ok");
        let mut store = create(&db_path, "s3cret");
        migrations::migrations()
            .to_version(store.connection_mut(), 32)
            .unwrap();
        drop(store);

        let reopened = open(&db_path, "s3cret").unwrap();
        let version: i64 = reopened
            .connection()
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, head);
        drop(reopened);

        let backups = db_path.with_file_name("backups");
        let found = std::fs::read_dir(&backups)
            .unwrap()
            .filter_map(Result::ok)
            .any(|e| {
                e.file_name().to_string_lossy().starts_with("pre-migrate-")
                    && e.path().extension().is_some_and(|x| x == "db")
            });
        assert!(
            found,
            "une sauvegarde pre-migrate-* doit exister dans {backups:?}"
        );
    }

    #[test]
    fn opening_current_schema_does_not_write_pre_migrate() {
        let db_path = temp_db_path("pre-migrate-skip");
        create(&db_path, "s3cret");
        open(&db_path, "s3cret").unwrap();
        let backups = db_path.with_file_name("backups");
        if backups.is_dir() {
            for e in std::fs::read_dir(&backups).unwrap() {
                let name = e.unwrap().file_name();
                assert!(
                    !name.to_string_lossy().starts_with("pre-migrate-"),
                    "pas de pre-migrate sur un coffre déjà à jour : {name:?}"
                );
            }
        }
    }

    #[test]
    fn failed_pre_migrate_backup_does_not_apply_migrations() {
        let db_path = temp_db_path("pre-migrate-fail");
        let mut store = create(&db_path, "s3cret");
        migrations::migrations()
            .to_version(store.connection_mut(), 32)
            .unwrap();
        drop(store);
        let backups = db_path.with_file_name("backups");
        std::fs::write(&backups, b"not-a-dir").unwrap();
        let err = open(&db_path, "s3cret").unwrap_err();
        assert!(
            matches!(err, StoreError::Io(_)),
            "échec pre-migrate (backups fichier) doit rester Io, pas WrongPassphrase : {err}"
        );
        assert!(
            !matches!(err, StoreError::WrongPassphrase | StoreError::SchemaTooNew),
            "ce n'est ni une mauvaise clé ni un schéma trop neuf : {err}"
        );
        std::fs::remove_file(&backups).unwrap();
        open(&db_path, "s3cret").unwrap();
        let found = std::fs::read_dir(&backups)
            .unwrap()
            .filter_map(Result::ok)
            .any(|e| e.file_name().to_string_lossy().starts_with("pre-migrate-"));
        assert!(
            found,
            "si la première ouverture avait migré, la seconde n'écrirait pas de pre-migrate"
        );
    }

    #[test]
    fn open_cached_with_a_staged_sidecar_still_returns_schema_too_new() {
        let db_path = temp_db_path("schema-too-new-cached-staged");
        let cache = InMemoryKeyCache::new();
        let store = create(&db_path, "s3cret");
        store
            .remember_with(Duration::from_secs(3600), &cache)
            .unwrap();
        let sidecar = kdf::read(&db_path).unwrap().unwrap();
        kdf::stage_rekey(&db_path, &sidecar.vault_id, &Passphrase::from("unused")).unwrap();
        store
            .connection()
            .pragma_update(None, "user_version", 9999)
            .unwrap();
        drop(store);
        let err = Store::open_cached_with(&db_path, &cache).unwrap_err();
        assert!(
            matches!(err, StoreError::SchemaTooNew),
            "attendu SchemaTooNew, obtenu : {err}"
        );
    }

    #[test]
    fn opening_with_staged_passphrase_still_returns_schema_too_new() {
        // Fenêtre F4 (v2→v3) : base déjà sous la nouvelle clé, sidecar committé encore ancien,
        // `.kdf.new` = nouveau. Ouverture avec la *nouvelle* passphrase emprunte le chemin
        // staged — SchemaTooNew ne doit pas devenir PassphraseChangeInterrupted.
        let db_path = temp_db_path("schema-too-new-staged");
        let mut store = create_v2(&db_path, "old-s3cret");
        let backups_dir = backups_dir_for("schema-too-new-staged");
        let backup_path = store
            .change_passphrase(
                &Passphrase::from("old-s3cret"),
                &Passphrase::from("new-s3cret"),
                &backups_dir,
            )
            .unwrap()
            .backup_path;
        store
            .connection()
            .pragma_update(None, "user_version", 9999)
            .unwrap();
        fs::copy(
            kdf::sidecar_path(&db_path),
            kdf::staged_sidecar_path(&db_path),
        )
        .unwrap();
        fs::copy(kdf::sidecar_path(&backup_path), kdf::sidecar_path(&db_path)).unwrap();
        drop(store);

        let err = open(&db_path, "new-s3cret").unwrap_err();
        assert!(
            matches!(err, StoreError::SchemaTooNew),
            "attendu SchemaTooNew, obtenu : {err}"
        );
    }

    #[test]
    fn two_processes_writing_concurrently_do_not_corrupt_the_vault() {
        let db_path = temp_db_path("concurrency");
        create(&db_path, "s3cret"); // crée le schéma une fois

        let handles: Vec<_> = (0..8)
            .map(|i| {
                let db_path = db_path.clone();
                thread::spawn(move || {
                    let store = open(&db_path, "s3cret").unwrap();
                    store
                        .connection()
                        .execute(
                            "INSERT INTO clients (id, name, created_at) VALUES (?1, ?2, '2026-08-29T00:00:00Z')",
                            rusqlite::params![format!("c{i}"), format!("Client {i}")],
                        )
                        .unwrap();
                })
            })
            .collect();
        for handle in handles {
            handle.join().unwrap();
        }

        let store = open(&db_path, "s3cret").unwrap();
        let count: i64 = store
            .connection()
            .query_row("SELECT count(*) FROM clients", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 8);
    }

    #[test]
    fn backup_then_restore_is_functionally_identical() {
        let original_path = temp_db_path("backup-original");
        let backup_path = temp_db_path("backup-copy").with_file_name("backup.db");
        let restored_path = temp_db_path("backup-restored");

        let store = create(&original_path, "s3cret");
        store
            .connection()
            .execute("INSERT INTO clients (id, name, created_at) VALUES ('c1', 'Argon Digital', '2026-08-29T00:00:00Z')", [])
            .unwrap();
        store.backup_to(&backup_path).unwrap();

        let restored =
            Store::restore_from(&backup_path, &restored_path, &Passphrase::from("s3cret")).unwrap();
        let name: String = restored
            .connection()
            .query_row("SELECT name FROM clients WHERE id = 'c1'", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(name, "Argon Digital");

        let err = Store::restore_from(
            &backup_path,
            &restored_path.with_file_name("wrong.db"),
            &Passphrase::from("not-the-passphrase"),
        )
        .unwrap_err();
        assert!(matches!(err, StoreError::WrongPassphrase));
    }

    #[test]
    fn backup_and_restore_refuse_to_overwrite_an_existing_destination() {
        let source_path = temp_db_path("overwrite-source");
        let victim_path = temp_db_path("overwrite-victim");
        let source = create(&source_path, "s3cret");
        // Un second coffre légitime à la destination : il ne doit jamais être écrasé.
        let _victim = create(&victim_path, "other-secret");

        let backup_err = source.backup_to(&victim_path).unwrap_err();
        assert!(matches!(backup_err, StoreError::BackupDestinationExists(_)));
        let restore_err = Store::restore_from(
            &source_path,
            &victim_path,
            &Passphrase::from("other-secret"),
        )
        .unwrap_err();
        assert!(matches!(
            restore_err,
            StoreError::BackupDestinationExists(_)
        ));

        // Le coffre visé reste intact et ouvrable avec SA passphrase.
        Store::open_with_passphrase(&victim_path, &Passphrase::from("other-secret")).unwrap();
    }

    #[test]
    fn backup_then_restore_carries_the_receipts_sidecar() {
        use crate::app::{Actor, ExecutionContext};
        use crate::domain::{PaperKind, PaperOrigin};
        use crate::papers::{NewPaper, archive_paper};
        use crate::receipts;

        let original_path = temp_db_path("backup-receipts-src");
        let backup_path = temp_db_path("backup-receipts-copy").with_file_name("backup.db");
        let restored_path = temp_db_path("backup-receipts-restored");

        let mut store = create(&original_path, "s3cret");
        let paper = match archive_paper(
            &mut store,
            NewPaper {
                kind: PaperKind::Statutes,
                origin: PaperOrigin::Uploaded,
                original_name: "statuts.pdf".into(),
                mime: "application/pdf".into(),
                period: None,
                issued_on: None,
                client_id: None,
                invoice_id: None,
                expense_id: None,
                fiscal_year_id: None,
                note: None,
                idempotency_key: None,
            },
            b"%PDF-1.4 statuts",
            &ExecutionContext::new(Actor::Human, false),
        )
        .unwrap()
        {
            crate::app::Outcome::Applied(p) => p,
            other => panic!("attendu Applied, obtenu {other:?}"),
        };
        store.backup_to(&backup_path).unwrap();

        let restored =
            Store::restore_from(&backup_path, &restored_path, &Passphrase::from("s3cret")).unwrap();
        assert_eq!(
            receipts::read(&restored, &paper.filename).unwrap(),
            b"%PDF-1.4 statuts"
        );
    }

    #[test]
    fn backup_of_a_vault_without_receipts_dir_still_succeeds() {
        let original_path = temp_db_path("backup-no-receipts-src");
        let backup_path = temp_db_path("backup-no-receipts-copy").with_file_name("backup.db");
        let store = create(&original_path, "s3cret");
        assert!(!store.receipts_dir().exists());
        store.backup_to(&backup_path).unwrap();
        assert!(backup_path.exists());
        assert!(!receipts_dir_of(&backup_path).exists());
    }

    #[test]
    fn lock_purges_the_cached_session_and_open_cached_then_fails() {
        let db_path = temp_db_path("lock");
        let cache = InMemoryKeyCache::new();
        let store = create(&db_path, "s3cret");
        store
            .remember_with(Duration::from_secs(3600), &cache)
            .unwrap();
        assert!(Store::open_cached_with(&db_path, &cache).is_ok());

        assert!(Store::lock_with(&db_path, &cache));
        let err = Store::open_cached_with(&db_path, &cache).unwrap_err();
        assert!(matches!(err, StoreError::Locked));
    }

    #[test]
    fn remembering_requires_an_explicit_call_open_with_passphrase_never_caches() {
        let db_path = temp_db_path("no-implicit-cache");
        let cache = InMemoryKeyCache::new();
        create(&db_path, "s3cret");
        assert!(Store::open_cached_with(&db_path, &cache).is_err());

        let store = open(&db_path, "s3cret").unwrap();
        assert!(
            Store::open_cached_with(&db_path, &InMemoryKeyCache::new()).is_err(),
            "open_with_passphrase ne doit jamais mettre la clé en cache implicitement"
        );
        store
            .remember_with(Duration::from_secs(60), &cache)
            .unwrap();
        assert!(Store::open_cached_with(&db_path, &cache).is_ok());
    }

    #[test]
    fn an_expired_session_is_refused_and_purged() {
        let db_path = temp_db_path("expired-session");
        let cache = InMemoryKeyCache::new();
        let store = create(&db_path, "s3cret");
        // TTL de zéro : déjà expiré au moment de la lecture.
        store.remember_with(Duration::ZERO, &cache).unwrap();

        let err = Store::open_cached_with(&db_path, &cache).unwrap_err();
        assert!(matches!(err, StoreError::Locked));
    }

    #[test]
    fn a_vault_recreated_at_the_same_path_never_reuses_the_previous_session() {
        let db_path = temp_db_path("recreate-no-reuse");
        let cache = InMemoryKeyCache::new();
        {
            let store = create(&db_path, "s3cret");
            store
                .remember_with(Duration::from_secs(3600), &cache)
                .unwrap();
        }
        fs::remove_file(&db_path).unwrap();
        fs::remove_file(kdf::sidecar_path(&db_path)).unwrap();
        create(&db_path, "another-passphrase");

        let err = Store::open_cached_with(&db_path, &cache).unwrap_err();
        assert!(matches!(err, StoreError::Locked));
    }

    #[test]
    fn store_debug_never_prints_key_material() {
        let db_path = temp_db_path("debug-redacted");
        let store = create(&db_path, "s3cret");
        let rendered = format!("{store:?}");
        assert!(!rendered.contains(&hex::encode(store.key.as_bytes())));
    }

    #[test]
    fn data_version_changes_after_a_commit_from_another_connection_on_the_same_file() {
        // C'est l'invariant dont dépend le rail d'audit temps réel de la GUI : sans démon ni
        // canal de notification, elle détecte une écriture d'un autre process en observant ce
        // pragma changer.
        let db_path = temp_db_path("data-version");
        let reader = create(&db_path, "s3cret");
        let before = reader.data_version().unwrap();

        let mut writer = open(&db_path, "s3cret").unwrap();
        writer
            .connection_mut()
            .execute("INSERT INTO clients (id, name, created_at) VALUES ('c1', 'Argon Digital', '2026-08-29T00:00:00Z')", [])
            .unwrap();

        let after = reader.data_version().unwrap();
        assert_ne!(
            before, after,
            "data_version doit changer après l'écriture d'un autre process"
        );
    }

    #[test]
    fn auto_backup_writes_once_when_stale_then_skips_while_fresh() {
        let store = create(&temp_db_path("auto-backup-src"), "s3cret");
        let backups_dir = temp_db_path("auto-backup-dest")
            .parent()
            .unwrap()
            .join("backups");

        let first = store
            .auto_backup_if_stale(&backups_dir, Duration::from_secs(3600))
            .unwrap();
        assert!(
            first.is_some(),
            "aucune sauvegarde n'existe encore : la première invocation doit en écrire une"
        );
        assert!(first.as_ref().unwrap().exists());

        let second = store
            .auto_backup_if_stale(&backups_dir, Duration::from_secs(3600))
            .unwrap();
        assert!(
            second.is_none(),
            "une sauvegarde fraîche existe déjà : la deuxième invocation ne doit rien écrire"
        );

        let third = store
            .auto_backup_if_stale(&backups_dir, Duration::ZERO)
            .unwrap();
        assert!(
            third.is_some(),
            "avec max_age = 0, la sauvegarde existante est toujours jugée périmée"
        );
    }

    #[test]
    fn a_backup_written_by_auto_backup_restores_to_a_functionally_identical_vault() {
        let mut store = create(&temp_db_path("auto-backup-restore-src"), "s3cret");
        store
            .connection_mut()
            .execute("INSERT INTO clients (id, name, created_at) VALUES ('c1', 'Argon Digital', '2026-08-29T00:00:00Z')", [])
            .unwrap();
        let backups_dir = temp_db_path("auto-backup-restore-dest")
            .parent()
            .unwrap()
            .join("backups");
        let backup_path = store
            .auto_backup_if_stale(&backups_dir, Duration::ZERO)
            .unwrap()
            .expect("aucune sauvegarde préexistante : celle-ci doit être écrite");

        let restored = Store::restore_from(
            &backup_path,
            &temp_db_path("auto-backup-restored"),
            &Passphrase::from("s3cret"),
        )
        .unwrap();
        let name: String = restored
            .connection()
            .query_row("SELECT name FROM clients WHERE id = 'c1'", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(name, "Argon Digital");
    }

    fn backups_dir_for(label: &str) -> PathBuf {
        temp_db_path(label).parent().unwrap().join("backups")
    }

    #[test]
    fn changing_the_passphrase_only_lets_the_new_one_open_the_vault() {
        let db_path = temp_db_path("change-reencrypts");
        let mut store = create(&db_path, "old-s3cret");
        store
            .connection()
            .execute("INSERT INTO clients (id, name, created_at) VALUES ('c1', 'Argon Digital', '2026-08-29T00:00:00Z')", [])
            .unwrap();

        let backup_path = store
            .change_passphrase(
                &Passphrase::from("old-s3cret"),
                &Passphrase::from("new-s3cret"),
                &backups_dir_for("change-reencrypts"),
            )
            .unwrap()
            .backup_path;
        assert!(backup_path.exists());

        let err = open(&db_path, "old-s3cret").unwrap_err();
        assert!(matches!(err, StoreError::WrongPassphrase));

        let reopened = open(&db_path, "new-s3cret").unwrap();
        let name: String = reopened
            .connection()
            .query_row("SELECT name FROM clients WHERE id = 'c1'", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(name, "Argon Digital");
        assert_eq!(
            crate::app::verify_chain(reopened.connection()).unwrap(),
            crate::app::ChainStatus::Intact
        );
    }

    #[test]
    fn changing_the_passphrase_of_a_v3_vault_rewrites_the_sidecar_but_never_the_database() {
        // Le cœur du lot 24 : un coffre neuf est v3 (clé maître enveloppée), et son changement
        // de passphrase est la réécriture atomique du seul sidecar — la base reste identique à
        // l'octet près, aucun sidecar en attente ni copie `.rekeyed` n'apparaît jamais.
        let db_path = temp_db_path("v3-change-no-reencrypt");
        let mut store = create(&db_path, "old-s3cret");
        assert_eq!(kdf::read(&db_path).unwrap().unwrap().version(), 3);
        store
            .connection()
            .execute("INSERT INTO clients (id, name, created_at) VALUES ('c1', 'Argon Digital', '2026-08-29T00:00:00Z')", [])
            .unwrap();

        let db_bytes_before = fs::read(&db_path).unwrap();
        let sidecar_before = fs::read(kdf::sidecar_path(&db_path)).unwrap();
        let account_before = kdf::read(&db_path).unwrap().unwrap().vault_id.as_account();

        let report = store
            .change_passphrase(
                &Passphrase::from("old-s3cret"),
                &Passphrase::from("new-s3cret"),
                &backups_dir_for("v3-change-no-reencrypt"),
            )
            .unwrap();
        assert!(!report.reencrypted);
        assert!(report.backup_path.exists());

        assert_eq!(
            fs::read(&db_path).unwrap(),
            db_bytes_before,
            "la base n'est jamais réécrite par un changement de passphrase v3"
        );
        assert_ne!(
            fs::read(kdf::sidecar_path(&db_path)).unwrap(),
            sidecar_before
        );
        assert!(kdf::read_staged(&db_path).unwrap().is_none());
        assert!(!rekeyed_path(&db_path).exists());

        let after = kdf::read(&db_path).unwrap().unwrap();
        assert_eq!(after.version(), 3);
        assert_eq!(after.vault_id.as_account(), account_before);

        drop(store);
        let err = open(&db_path, "old-s3cret").unwrap_err();
        assert!(matches!(err, StoreError::WrongPassphrase));
        let reopened = open(&db_path, "new-s3cret").unwrap();
        let name: String = reopened
            .connection()
            .query_row("SELECT name FROM clients WHERE id = 'c1'", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(name, "Argon Digital");

        // La sauvegarde préalable, elle, s'ouvre toujours avec l'ANCIENNE passphrase : son
        // `.kdf` copié enveloppe encore la clé maître sous l'ancienne enveloppe.
        Store::restore_from(
            &report.backup_path,
            &temp_db_path("v3-change-no-reencrypt-restored"),
            &Passphrase::from("old-s3cret"),
        )
        .unwrap();
    }

    #[test]
    fn changing_the_passphrase_of_a_v2_vault_migrates_it_to_v3_by_reencrypting() {
        let db_path = temp_db_path("v2-migrates-to-v3");
        let mut store = create_v2(&db_path, "old-s3cret");
        store
            .connection()
            .execute("INSERT INTO clients (id, name, created_at) VALUES ('c1', 'Argon Digital', '2026-08-29T00:00:00Z')", [])
            .unwrap();
        let db_bytes_before = fs::read(&db_path).unwrap();

        let report = store
            .change_passphrase(
                &Passphrase::from("old-s3cret"),
                &Passphrase::from("new-s3cret"),
                &backups_dir_for("v2-migrates-to-v3"),
            )
            .unwrap();
        assert!(report.reencrypted);

        assert_ne!(
            fs::read(&db_path).unwrap(),
            db_bytes_before,
            "la migration v2 -> v3 ré-chiffre réellement la base sous la clé maître neuve"
        );
        let after = kdf::read(&db_path).unwrap().unwrap();
        assert_eq!(after.version(), 3);

        drop(store);
        let reopened = open(&db_path, "new-s3cret").unwrap();
        let name: String = reopened
            .connection()
            .query_row("SELECT name FROM clients WHERE id = 'c1'", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(name, "Argon Digital");
    }

    #[test]
    fn changing_the_passphrase_requires_the_current_one_even_on_an_already_open_store() {
        let db_path = temp_db_path("change-requires-current");
        let mut store = create(&db_path, "old-s3cret");
        let sidecar_before = fs::read(kdf::sidecar_path(&db_path)).unwrap();

        let err = store
            .change_passphrase(
                &Passphrase::from("totally-wrong"),
                &Passphrase::from("new-s3cret"),
                &backups_dir_for("change-requires-current"),
            )
            .unwrap_err();
        assert!(matches!(err, StoreError::WrongPassphrase));

        let sidecar_after = fs::read(kdf::sidecar_path(&db_path)).unwrap();
        assert_eq!(sidecar_before, sidecar_after);
        assert!(open(&db_path, "old-s3cret").is_ok());
    }

    #[test]
    fn changing_the_passphrase_writes_a_mandatory_backup_that_still_opens_with_the_old_one() {
        let db_path = temp_db_path("change-mandatory-backup");
        let mut store = create(&db_path, "old-s3cret");

        let backup_path = store
            .change_passphrase(
                &Passphrase::from("old-s3cret"),
                &Passphrase::from("new-s3cret"),
                &backups_dir_for("change-mandatory-backup"),
            )
            .unwrap()
            .backup_path;

        assert!(
            backup_path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("pre-passphrase-change-")
        );
        Store::restore_from(
            &backup_path,
            &temp_db_path("change-mandatory-backup-restored"),
            &Passphrase::from("old-s3cret"),
        )
        .unwrap();
    }

    #[test]
    fn changing_the_passphrase_upgrades_legacy_argon2_parameters_and_draws_a_fresh_salt() {
        let db_path = temp_db_path("change-upgrades-legacy");
        // Sidecar v1 fabriqué à la main, comme les tests de `kdf` — jamais produit par
        // `Store::create`, qui écrit v2 depuis toujours. Le coffre chiffré derrière est
        // construit avec les mêmes primitives internes que `open_with_key`, pour obtenir un
        // vrai coffre v1 authentique plutôt qu'un fichier vide qui ne prouverait rien.
        let salt = [5u8; kdf::SALT_LEN];
        let mut bytes = vec![1u8];
        bytes.extend_from_slice(&salt);
        fs::create_dir_all(db_path.parent().unwrap()).unwrap();
        fs::write(kdf::sidecar_path(&db_path), &bytes).unwrap();

        let v1_sidecar = kdf::read(&db_path).unwrap().unwrap();
        assert!(v1_sidecar.is_legacy());
        let key = kdf::derive_key(
            &Passphrase::from("old-s3cret"),
            v1_sidecar.salt(),
            v1_sidecar.cost(),
        )
        .unwrap();
        Store::open_with_key(&db_path, key, v1_sidecar.vault_id.clone()).unwrap();

        let mut store = open(&db_path, "old-s3cret").unwrap(); // migre v1 -> v2 au passage
        let migrated = kdf::read(&db_path).unwrap().unwrap();
        assert!(!migrated.is_legacy());
        assert_eq!(
            migrated.salt(),
            &salt,
            "la migration v1->v2 conserve le sel"
        );

        let backup_path = store
            .change_passphrase(
                &Passphrase::from("old-s3cret"),
                &Passphrase::from("new-s3cret"),
                &backups_dir_for("change-upgrades-legacy"),
            )
            .unwrap()
            .backup_path;
        assert!(backup_path.exists());

        let after = kdf::read(&db_path).unwrap().unwrap();
        assert!(!after.is_legacy());
        assert_eq!(after.cost().m_cost, kdf::Argon2Cost::for_new_vault().m_cost);
        assert_ne!(after.salt(), &salt);
    }

    #[test]
    fn changing_the_passphrase_keeps_the_vault_id_and_purges_the_cached_session() {
        let db_path = temp_db_path("change-keeps-vault-id");
        let cache = InMemoryKeyCache::new();
        let mut store = create(&db_path, "old-s3cret");
        let account_before = kdf::read(&db_path).unwrap().unwrap().vault_id.as_account();
        store
            .remember_with(Duration::from_secs(3600), &cache)
            .unwrap();
        assert!(Store::open_cached_with(&db_path, &cache).is_ok());

        store
            .change_passphrase_with(
                &Passphrase::from("old-s3cret"),
                &Passphrase::from("new-s3cret"),
                &backups_dir_for("change-keeps-vault-id"),
                &cache,
            )
            .unwrap();

        let account_after = kdf::read(&db_path).unwrap().unwrap().vault_id.as_account();
        assert_eq!(account_before, account_after);
        let err = Store::open_cached_with(&db_path, &cache).unwrap_err();
        assert!(matches!(err, StoreError::Locked));
    }

    #[test]
    fn two_processes_cannot_rekey_a_v2_vault_that_is_still_open_elsewhere() {
        // Une connexion simplement ouverte mais inactive ne tient aucun verrou en mode WAL — ce
        // n'est vrai que le temps d'une transaction en cours. La sonde `journal_mode = DELETE`
        // ne peut donc détecter qu'une contention réelle, pas la seule présence d'un `Store`
        // ouvert ailleurs : ce test simule la vraie contention (une transaction d'écriture en
        // cours sur une seconde connexion), la seule que SQLite lui-même expose. Elle ne
        // concerne que le changement **avec re-chiffrement** (coffre v2) : un coffre v3 ne
        // touche pas la base et n'a aucune exclusivité à prendre — voir le test suivant.
        let db_path = temp_db_path("change-vault-busy");
        let mut store = create_v2(&db_path, "old-s3cret");
        store
            .connection()
            .execute("INSERT INTO clients (id, name, created_at) VALUES ('c1', 'Argon Digital', '2026-08-29T00:00:00Z')", [])
            .unwrap();
        let second = open(&db_path, "old-s3cret").unwrap();
        second
            .connection()
            .execute_batch("BEGIN IMMEDIATE;")
            .unwrap();

        let err = store
            .change_passphrase(
                &Passphrase::from("old-s3cret"),
                &Passphrase::from("new-s3cret"),
                &backups_dir_for("change-vault-busy"),
            )
            .unwrap_err();
        assert!(matches!(err, StoreError::VaultBusy));

        second.connection().execute_batch("ROLLBACK;").unwrap();
        assert!(kdf::read_staged(&db_path).unwrap().is_none());
        assert!(!rekeyed_path(&db_path).exists());
        let reopened = open(&db_path, "old-s3cret").unwrap();
        let count: i64 = reopened
            .connection()
            .query_row("SELECT count(*) FROM clients", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn a_v3_vault_changes_passphrase_even_while_another_connection_is_writing() {
        // Contrepartie du test précédent : un coffre v3 change de passphrase sans toucher la
        // base, donc une transaction d'écriture en cours ailleurs ne le gêne pas — plus de
        // `VaultBusy` possible sur ce chemin.
        let db_path = temp_db_path("v3-change-while-writing");
        let mut store = create(&db_path, "old-s3cret");
        let second = open(&db_path, "old-s3cret").unwrap();
        second
            .connection()
            .execute_batch("BEGIN IMMEDIATE; INSERT INTO clients (id, name, created_at) VALUES ('c1', 'Argon Digital', '2026-08-29T00:00:00Z');")
            .unwrap();

        let report = store
            .change_passphrase(
                &Passphrase::from("old-s3cret"),
                &Passphrase::from("new-s3cret"),
                &backups_dir_for("v3-change-while-writing"),
            )
            .unwrap();
        assert!(!report.reencrypted);

        // L'écriture concurrente aboutit normalement : la clé du coffre n'a pas changé.
        second.connection().execute_batch("COMMIT;").unwrap();
        drop(second);
        drop(store);

        let reopened = open(&db_path, "new-s3cret").unwrap();
        let count: i64 = reopened
            .connection()
            .query_row("SELECT count(*) FROM clients", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn an_interrupted_v2_to_v3_migration_is_finished_on_the_next_open_with_the_new_passphrase() {
        // La fenêtre F4 (base basculée, sidecar pas encore) n'existe plus que pour un changement
        // **avec re-chiffrement**, c'est-à-dire la migration v2 → v3 : un coffre déjà v3 change
        // de passphrase par un unique `write_atomic`, sans jamais toucher la base — reconstruire
        // « son » état F4 par copies de fichiers redonnerait simplement un coffre valide sous
        // l'ancienne passphrase plus un orphelin `.kdf.new`, pas une interruption.
        let db_path = temp_db_path("interrupted-finishes");
        let mut store = create_v2(&db_path, "old-s3cret");
        store
            .connection()
            .execute("INSERT INTO clients (id, name, created_at) VALUES ('c1', 'Argon Digital', '2026-08-29T00:00:00Z')", [])
            .unwrap();
        let backups_dir = backups_dir_for("interrupted-finishes");
        let backup_path = store
            .change_passphrase(
                &Passphrase::from("old-s3cret"),
                &Passphrase::from("new-s3cret"),
                &backups_dir,
            )
            .unwrap()
            .backup_path;

        // Reconstruire l'état F4 (base neuve, sidecar encore ancien) à partir d'un changement
        // déjà terminé : copier le sidecar désormais committé (nouveau, v3) vers `.kdf.new`,
        // puis restaurer l'ancien sidecar (celui de la sauvegarde préalable, v2) comme committé.
        fs::copy(
            kdf::sidecar_path(&db_path),
            kdf::staged_sidecar_path(&db_path),
        )
        .unwrap();
        fs::copy(kdf::sidecar_path(&backup_path), kdf::sidecar_path(&db_path)).unwrap();
        drop(store);

        let reopened = open(&db_path, "new-s3cret").unwrap();
        assert!(kdf::read_staged(&db_path).unwrap().is_none());
        let name: String = reopened
            .connection()
            .query_row("SELECT name FROM clients WHERE id = 'c1'", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(name, "Argon Digital");
        let committed = kdf::read(&db_path).unwrap().unwrap();
        assert_eq!(committed.version(), 3, "la bascule terminée est bien la v3");
        assert!(
            committed
                .key_from_passphrase(&Passphrase::from("new-s3cret"))
                .is_ok()
        );
    }

    #[test]
    fn an_interrupted_v2_to_v3_migration_reports_itself_rather_than_a_wrong_passphrase() {
        let db_path = temp_db_path("interrupted-reports-itself");
        let mut store = create_v2(&db_path, "old-s3cret");
        let backups_dir = backups_dir_for("interrupted-reports-itself");
        let backup_path = store
            .change_passphrase(
                &Passphrase::from("old-s3cret"),
                &Passphrase::from("new-s3cret"),
                &backups_dir,
            )
            .unwrap()
            .backup_path;

        fs::copy(
            kdf::sidecar_path(&db_path),
            kdf::staged_sidecar_path(&db_path),
        )
        .unwrap();
        fs::copy(kdf::sidecar_path(&backup_path), kdf::sidecar_path(&db_path)).unwrap();
        drop(store);

        let err = open(&db_path, "old-s3cret").unwrap_err();
        assert!(matches!(err, StoreError::PassphraseChangeInterrupted(_)));
        assert!(
            kdf::read_staged(&db_path).unwrap().is_some(),
            "l'échec avec l'ancienne passphrase ne doit pas consommer le sidecar en attente"
        );
    }

    #[test]
    fn an_orphan_staged_sidecar_is_discarded_on_the_next_successful_open() {
        let db_path = temp_db_path("orphan-staged-discarded");
        let store = create(&db_path, "s3cret");
        let sidecar = kdf::read(&db_path).unwrap().unwrap();
        kdf::stage_rekey(&db_path, &sidecar.vault_id, &Passphrase::from("unused")).unwrap();
        drop(store);

        assert!(kdf::read_staged(&db_path).unwrap().is_some());
        open(&db_path, "s3cret").unwrap();
        assert!(kdf::read_staged(&db_path).unwrap().is_none());
    }

    #[test]
    fn data_survives_a_passphrase_change_across_every_table() {
        let db_path = temp_db_path("change-data-survives");
        let mut store = create(&db_path, "old-s3cret");
        store
            .connection()
            .execute("INSERT INTO clients (id, name, created_at) VALUES ('c1', 'Argon Digital', '2026-08-29T00:00:00Z')", [])
            .unwrap();
        let before_tables: i64 = store
            .connection()
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table'",
                [],
                |row| row.get(0),
            )
            .unwrap();

        store
            .change_passphrase(
                &Passphrase::from("old-s3cret"),
                &Passphrase::from("new-s3cret"),
                &backups_dir_for("change-data-survives"),
            )
            .unwrap();

        let after_tables: i64 = store
            .connection()
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(before_tables, after_tables);
        let name: String = store
            .connection()
            .query_row("SELECT name FROM clients WHERE id = 'c1'", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(name, "Argon Digital");
        assert_eq!(
            crate::app::verify_chain(store.connection()).unwrap(),
            crate::app::ChainStatus::Intact
        );
    }

    /// Lot 36 : si la base ne peut pas être créée après l'écriture du sidecar, rien ne reste —
    /// un `.kdf` orphelin faisait croire à un coffre existant et bloquait toute nouvelle
    /// tentative. Le cas est reproduit avec un lien symbolique vers un répertoire **non
    /// inscriptible** : le sidecar (à côté du lien) s'écrit, la base (derrière le lien) ne peut
    /// pas être créée.
    #[cfg(unix)]
    #[test]
    fn a_failed_creation_leaves_no_orphan_sidecar_behind() {
        use std::os::unix::fs::PermissionsExt;
        let db_path = temp_db_path("atomic-create");
        let dir = db_path.parent().unwrap();
        let read_only = dir.join("read-only");
        fs::create_dir_all(&read_only).unwrap();
        fs::set_permissions(&read_only, fs::Permissions::from_mode(0o500)).unwrap();
        if fs::File::create(read_only.join("probe")).is_ok() {
            // root ignore les permissions : le scénario n'est pas reproductible ici.
            return;
        }
        std::os::unix::fs::symlink(read_only.join("vault.db"), &db_path).unwrap();

        let err = Store::create(&db_path, &Passphrase::from("s3cret")).unwrap_err();
        assert!(
            !matches!(err, StoreError::VaultAlreadyExists(_)),
            "l'échec vient de la base, pas d'un coffre existant : {err}"
        );
        assert!(
            !kdf::sidecar_path(&db_path).exists(),
            "le sidecar écrit avant l'échec doit avoir été retiré"
        );
        // Une seconde tentative échoue pour la même raison — jamais « coffre existant ».
        let again = Store::create(&db_path, &Passphrase::from("s3cret")).unwrap_err();
        assert!(
            !matches!(again, StoreError::VaultAlreadyExists(_)),
            "{again}"
        );
    }
}
