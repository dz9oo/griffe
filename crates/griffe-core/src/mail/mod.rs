[... earlier output omitted: 1343 lines, 46961 characters dropped from the start ...]
        let mut store = test_store("mail-cap");
        save_ready(&mut store);
        let now = OffsetDateTime::now_utc();
        let stamp = super::store::stamp(now).unwrap();
        for index in 0..30 {
            store
                .connection_mut()
                .execute(
                    "INSERT INTO outbound_mail (
                        id, kind, status, from_address, to_address, subject, body, message_id,
                        send_after, created_at, updated_at
                     ) VALUES (?1, 'trial', 'sent', 'camille@studio.test', 'marie@acme.test',
                               'Déjà', 'corps', ?2, ?3, ?3, ?3)",
                    rusqlite::params![
                        format!("sent-{index}"),
                        format!("<sent-{index}@griffe.local>"),
                        stamp
                    ],
                )
                .unwrap();
        }
        Executor::new(&mut store)
            .execute(
                &ArmOutbound {
                    kind: "trial".into(),
                    anchor: None,
                    to_address: "marie@acme.test".into(),
                    subject: "Trop".into(),
                    body: "Encore.".into(),
                    delay_secs: 0,
                    session_token: None,
                    follow_subject: None,
                    follow_subject_id: None,
                    follow_cycle: None,
                    follow_step: None,
                    client_id: None,
                    in_reply_to: None,
                    references: None,
                },
                &human(),
            )
            .unwrap();
        let batch = take_due(
            &mut store,
            &human(),
            "fenetre",
            now + Duration::seconds(1),
            now.date(),
            true,
        )
        .unwrap();
        assert!(batch.is_none());
    }

    #[test]
    fn a_refused_server_keeps_the_letter() {
        let mut store = test_store("mail-fail");
        save_ready(&mut store);
        Executor::new(&mut store)
            .execute(
                &ArmOutbound {
                    kind: "trial".into(),
                    anchor: None,
                    to_address: "camille@studio.test".into(),
                    subject: "Essai".into(),
                    body: "Une ligne.".into(),
                    delay_secs: 0,
                    session_token: None,
                    follow_subject: None,
                    follow_subject_id: None,
                    follow_cycle: None,
                    follow_step: None,
                    client_id: None,
                    in_reply_to: None,
                    references: None,
                },
                &human(),
            )
            .unwrap();
        let now = OffsetDateTime::now_utc() + Duration::seconds(1);
        let batch = take_due(&mut store, &human(), "fenetre", now, now.date(), true)
            .unwrap()
            .unwrap();
        let id = batch.letters[0].id.clone();
        engage(&mut store, &id);
        let recorder = RecordingMail::failing(MailSubmitError::Auth);
        let outcomes = deliver_with(&recorder, batch);
        record_deliveries(&mut store, &human(), now.date(), &outcomes).unwrap();
        let error: String = store
            .connection()
            .query_row(
                "SELECT error FROM outbound_mail WHERE subject = 'Essai'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(error.contains("mot de passe d'application"));
    }

    #[test]
    fn clearing_the_secret_removes_it() {
        let mut store = test_store("mail-clear-secret");
        save_ready(&mut store);
        Executor::new(&mut store)
            .execute(
                &RecordMailProbe {
                    ok: true,
                    detail: PROBE_OK_SENTENCE.to_string(),
                },
                &human(),
            )
            .unwrap();
        Executor::new(&mut store)
            .execute(&ClearMailSecret, &human())
            .unwrap();
        let account = profile(store.connection()).unwrap();
        assert!(!account.has_secret);
        assert!(account.probe.is_none());
    }

    #[test]
    fn a_new_account_forgets_the_previous_probe_and_the_verdict_stays_short() {
        let mut store = test_store("mail-probe");
        save_ready(&mut store);
        let sentence = PROBE_OK_SENTENCE.to_string();
        Executor::new(&mut store)
            .execute(
                &RecordMailProbe {
                    ok: true,
                    detail: sentence.clone(),
                },
                &human(),
            )
            .unwrap();
        let account = profile(store.connection()).unwrap();
        let probe = account.probe.expect("verdict");
        assert!(probe.ok);
        assert_eq!(probe.detail, sentence);
        let entries = recent_audit_entries(store.connection(), 0, 20).unwrap();
        let recorded = entries
            .iter()
            .find(|entry| entry.command_name == "mail.record_probe")
            .unwrap();
        assert!(recorded.command_json.contains("identifiant est accepté"));
        assert!(!recorded.command_json.contains("mot-de-passe"));

        save_ready(&mut store);
        assert!(profile(store.connection()).unwrap().probe.is_none());

        let long = format!("x{}", "y".repeat(400));
        Executor::new(&mut store)
            .execute(
                &RecordMailProbe {
                    ok: false,
                    detail: format!("refus\n{long}"),
                },
                &human(),
            )
            .unwrap();
        let probe = profile(store.connection()).unwrap().probe.expect("refus");
        assert!(!probe.ok);
        assert_eq!(probe.detail.chars().count(), 160);
        assert!(!probe.detail.contains('\n'));
    }

    #[test]
    fn icloud_ignores_a_posted_copy_host() {
        let mut store = test_store("mail-icloud-copy");
        let Outcome::Applied(()) = Executor::new(&mut store)
            .execute(
                &SaveMailAccount {
                    from_name: None,
                    from_address: "camille@studio.test".into(),
                    host: "ailleurs.test".into(),
                    port: 25,
                    tls: "plain".into(),
                    username: "camille@icloud.test".into(),
                    preset: "icloud".into(),
                    imap_host: "evil.test".into(),
                    imap_port: 143,
                },
                &human(),
            )
            .unwrap()
        else {
            panic!("compte");
        };
        let account = profile(store.connection()).unwrap();
        assert!(account.imap_host.is_empty());
        let target = account.copy_target().expect("iCloud a une copie");
        assert_eq!(target.host, "imap.mail.me.com");
        assert_eq!(target.port, 993);
    }

    #[test]
    fn a_custom_copy_port_other_than_993_is_refused() {
        let mut store = test_store("mail-copy-port");
        let err = Executor::new(&mut store)
            .execute(
                &SaveMailAccount {
                    from_name: None,
                    from_address: "camille@studio.test".into(),
                    host: "smtp.exemple.test".into(),
                    port: 587,
                    tls: "starttls".into(),
                    username: "camille@studio.test".into(),
                    preset: "custom".into(),
                    imap_host: "imap.exemple.test".into(),
                    imap_port: 143,
                },
                &human(),
            )
            .unwrap_err();
        assert!(matches!(err, AppError::Domain(msg) if msg.contains("993")));
    }

    #[test]
    fn a_ready_icloud_account_waits_until_the_addresses_are_chosen() {
        let mut store = test_store("mail-wait-addresses");
        save_ready(&mut store);
        assert!(releve_plan(&store).unwrap().is_none());
        assert!(releve_waits(&store).unwrap());
        let human = human();
        Executor::new(&mut store)
            .execute(
                &SetKeptAddresses {
                    addresses: vec!["camille@icloud.test".into()],
                    all: false,
                },
                &human,
            )
            .unwrap();
        let plan = releve_plan(&store).unwrap().expect("liste");
        assert_eq!(plan.kept, vec!["camille@icloud.test".to_string()]);
        assert_eq!(plan.endpoint.host, "imap.mail.me.com");
        assert!(!releve_waits(&store).unwrap());
        Executor::new(&mut store)
            .execute(
                &SetKeptAddresses {
                    addresses: vec!["ailleurs@icloud.test".into()],
                    all: true,
                },
                &human,
            )
            .unwrap();
        let whole = releve_plan(&store).unwrap().expect("tout");
        assert!(whole.kept.is_empty());
        Executor::new(&mut store)
            .execute(
                &SetKeptAddresses {
                    addresses: Vec::new(),
                    all: false,
                },
                &human,
            )
            .unwrap();
        assert!(releve_plan(&store).unwrap().is_none());
        assert!(releve_waits(&store).unwrap());
        assert_eq!(
            profile(store.connection()).unwrap().kept_scope,
            crate::mail::KeptScope::Pending
        );
    }

    fn new_client(store: &mut crate::store::Store, name: &str) -> crate::domain::ClientId {
        match Executor::new(store)
            .execute(
                &CreateClient {
                    name: name.to_string(),
                    siren: None,
                    vat_number: None,
                    address: None,
                },
                &human(),
            )
            .unwrap()
        {
            Outcome::Applied(id) => id,
            other => panic!("{other:?}"),
        }
    }

    fn new_contact(
        store: &mut crate::store::Store,
        client_id: crate::domain::ClientId,
        name: &str,
        email: &str,
    ) -> crate::domain::ContactId {
        match Executor::new(store)
            .execute(
                &CreateContact {
                    client_id,
                    name: name.to_string(),
                    email: Some(email.to_string()),
                    phone: None,
                    role: None,
                    given_name: String::new(),
                    family_name: String::new(),
                    civility: None,
                    structured: false,
                },
                &human(),
            )
            .unwrap()
        {
            Outcome::Applied(id) => id,
            other => panic!("{other:?}"),
        }
    }

    fn arm_fiche(
        store: &mut crate::store::Store,
        client_id: crate::domain::ClientId,
        to: &str,
        subject: &str,
    ) -> String {
        match Executor::new(store)
            .execute(
                &ArmOutbound {
                    kind: "letter".into(),
                    anchor: Some(subject.to_string()),
                    to_address: to.to_string(),
                    subject: subject.to_string(),
                    body: "Une ligne.".into(),
                    delay_secs: 0,
                    session_token: None,
                    follow_subject: None,
                    follow_subject_id: None,
                    follow_cycle: None,
                    follow_step: None,
                    client_id: Some(client_id.to_string()),
                    in_reply_to: None,
                    references: None,
                },
                &human(),
            )
            .unwrap()
        {
            Outcome::Applied(id) => id,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_claim_uses_the_correspondent_after_the_fiche_changes() {
        let mut store = test_store("mail-fiche-live");
        save_ready(&mut store);
        let client_id = new_client(&mut store, "Atelier Nord");
        let contact_id = new_contact(&mut store, client_id, "Marie", "marie@exemple.test");
        new_contact(&mut store, client_id, "Aaron", "aaron@exemple.test");
        arm_fiche(&mut store, client_id, "marie@exemple.test", "Bonjour");
        Executor::new(&mut store)
            .execute(
                &UpdateContact {
                    id: contact_id,
                    revision: 1,
                    name: "Aline".into(),
                    email: Some("aline@exemple.test".into()),
                    phone: None,
                    role: None,
                    given_name: String::new(),
                    family_name: String::new(),
                    civility: None,
                    structured: false,
                },
                &human(),
            )
            .unwrap();
        let now = OffsetDateTime::now_utc() + Duration::seconds(1);
        let batch = take_due(&mut store, &human(), "fenetre", now, now.date(), true)
            .unwrap()
            .expect("réclamée");
        assert_eq!(batch.letters[0].message.to_address, "aline@exemple.test");
    }

    #[test]
    fn a_missing_fiche_address_fails_the_letter_and_a_retry_reads_it_again() {
        let mut store = test_store("mail-fiche-missing");
        save_ready(&mut store);
        let client_id = new_client(&mut store, "Atelier Sud");
        let contact_id = new_contact(&mut store, client_id, "Marie", "marie@exemple.test");
        let armed = arm_fiche(&mut store, client_id, "marie@exemple.test", "Bonjour");
        Executor::new(&mut store)
            .execute(
                &UpdateContact {
                    id: contact_id,
                    revision: 1,
                    name: "Marie".into(),
                    email: Some("pas une adresse".into()),
                    phone: None,
                    role: None,
                    given_name: String::new(),
                    family_name: String::new(),
                    civility: None,
                    structured: false,
                },
                &human(),
            )
            .unwrap();
        let now = OffsetDateTime::now_utc() + Duration::seconds(1);
        assert!(
            take_due(&mut store, &human(), "fenetre", now, now.date(), true)
                .unwrap()
                .is_none()
        );
        let (status, to_address, error): (String, String, String) = store
            .connection()
            .query_row(
                "SELECT status, to_address, error FROM outbound_mail WHERE id = ?1",
                [armed.clone()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(status, "failed");
        assert_eq!(to_address, "marie@exemple.test");
        assert_eq!(error, MISSING_ADDRESS);
        let refused = Executor::new(&mut store)
            .execute(
                &RetryOutbound {
                    id: armed.clone(),
                    session_token: None,
                },
                &human(),
            )
            .unwrap_err();
        assert!(matches!(
            refused,
            AppError::Domain(message) if message == MailError::MissingAddress.to_string()
        ));
        let armed_count: i64 = store
            .connection()
            .query_row(
                "SELECT COUNT(*) FROM outbound_mail WHERE status = 'armed'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(armed_count, 0);

        Executor::new(&mut store)
            .execute(
                &UpdateContact {
                    id: contact_id,
                    revision: 2,
                    name: "Marie".into(),
                    email: Some("aline@exemple.test".into()),
                    phone: None,
                    role: None,
                    given_name: String::new(),
                    family_name: String::new(),
                    civility: None,
                    structured: false,
                },
                &human(),
            )
            .unwrap();
        Executor::new(&mut store)
            .execute(
                &RetryOutbound {
                    id: armed,
                    session_token: None,
                },
                &human(),
            )
            .unwrap();
        let fresh: String = store
            .connection()
            .query_row(
                "SELECT to_address FROM outbound_mail WHERE status = 'armed'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(fresh, "aline@exemple.test");
    }

    #[test]
    fn choosing_the_correspondent_is_reread_and_a_cleared_address_holds_the_letter() {
        let mut store = test_store("mail-fiche-choice");
        save_ready(&mut store);
        let client_id = new_client(&mut store, "Mairie");
        Executor::new(&mut store)
            .execute(
                &UpdateClient {
                    id: client_id,
                    revision: 1,
                    name: "Mairie".into(),
                    siren: None,
                    vat_number: None,
                    address: None,
                    switchboard_email: Some("accueil@mairie.example".into()),
                    switchboard_phone: None,
                },
                &human(),
            )
            .unwrap();
        let contact_id = new_contact(&mut store, client_id, "Camille", "camille@mairie.example");
        let armed = arm_fiche(&mut store, client_id, "camille@mairie.example", "Personne");
        let kind: String = store
            .connection()
            .query_row(
                "SELECT recipient FROM outbound_mail WHERE id = ?1",
                [armed],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(kind, "correspondent");
        Executor::new(&mut store)
            .execute(
                &UpdateContact {
                    id: contact_id,
                    revision: 1,
                    name: "Camille".into(),
                    email: Some("riviere@mairie.example".into()),
                    phone: None,
                    role: None,
                    given_name: String::new(),
                    family_name: String::new(),
                    civility: None,
                    structured: false,
                },
                &human(),
            )
            .unwrap();
        let now = OffsetDateTime::now_utc() + Duration::seconds(1);
        let batch = take_due(&mut store, &human(), "fenetre", now, now.date(), true)
            .unwrap()
            .expect("réclamée");
        assert_eq!(
            batch.letters[0].message.to_address,
            "riviere@mairie.example"
        );

        arm_fiche(&mut store, client_id, "riviere@mairie.example", "Retenue");
        Executor::new(&mut store)
            .execute(
                &UpdateContact {
                    id: contact_id,
                    revision: 2,
                    name: "Camille".into(),
                    email: None,
                    phone: None,
                    role: None,
                    given_name: String::new(),
                    family_name: String::new(),
                    civility: None,
                    structured: true,
                },
                &human(),
            )
            .unwrap();
        let later = now + Duration::seconds(2);
        assert!(
            take_due(&mut store, &human(), "fenetre", later, later.date(), true)
                .unwrap()
                .is_none()
        );
        let (status, to_address, error): (String, String, String) = store
            .connection()
            .query_row(
                "SELECT status, to_address, error FROM outbound_mail WHERE subject = 'Retenue'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(status, "failed");
        assert_eq!(to_address, "riviere@mairie.example");
        assert_ne!(to_address, "accueil@mairie.example");
        assert_eq!(error, MISSING_ADDRESS);
    }

    #[test]
    fn deleting_the_correspondent_does_not_send_to_someone_else() {
        let mut store = test_store("mail-fiche-deleted");
        save_ready(&mut store);
        let client_id = new_client(&mut store, "Atelier Ouest");
        let contact_id = new_contact(&mut store, client_id, "Marie", "marie@exemple.test");
        new_contact(&mut store, client_id, "Aaron", "aaron@exemple.test");
        Executor::new(&mut store)
            .execute(
                &DeleteContact {
                    id: contact_id,
                    revision: 1,
                },
                &human(),
            )
            .unwrap();
        arm_fiche(&mut store, client_id, "marie@exemple.test", "Orpheline");
        let now = OffsetDateTime::now_utc() + Duration::seconds(1);
        assert!(
            take_due(&mut store, &human(), "fenetre", now, now.date(), true)
                .unwrap()
                .is_none()
        );
        let error: String = store
            .connection()
            .query_row(
                "SELECT error FROM outbound_mail WHERE subject = 'Orpheline'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(error, MISSING_ADDRESS);
    }

    #[test]
    fn a_failed_copy_leaves_the_letter_sent_and_waits_a_minute() {
        let mut store = test_store("mail-copy-retry");
        save_ready(&mut store);
        Executor::new(&mut store)
            .execute(
                &ArmOutbound {
                    kind: "trial".into(),
                    anchor: None,
                    to_address: "camille@studio.test".into(),
                    subject: "Essai".into(),
                    body: "Une ligne.".into(),
                    delay_secs: 0,
                    session_token: None,
                    follow_subject: None,
                    follow_subject_id: None,
                    follow_cycle: None,
                    follow_step: None,
                    client_id: None,
                    in_reply_to: None,
                    references: None,
                },
                &human(),
            )
            .unwrap();
        let now = OffsetDateTime::now_utc() + Duration::seconds(1);
        let batch = take_due(&mut store, &human(), "fenetre", now, now.date(), true)
            .unwrap()
            .expect("réclamée");
        let id = batch.letters[0].id.clone();
        drop(batch);
        engage(&mut store, &id);
        let outcomes = vec![DeliveryOutcome {
            id,
            result: Ok(SubmissionReceipt {
                message_id: "<essai@griffe.local>".into(),
                smtp_response: "250".into(),
            }),
            copy: SentCopyStatus::Failed("La copie n'a pas pu être déposée.".into()),
        }];
        record_deliveries(&mut store, &human(), now.date(), &outcomes).unwrap();
        let (status, sent_copy): (String, String) = store
            .connection()
            .query_row(
                "SELECT status, sent_copy FROM outbound_mail WHERE subject = 'Essai'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(status, "sent");
        assert_eq!(sent_copy, "failed");
        let tick = mail_tick(store.connection(), "fenetre", now, now.date(), true).unwrap();
        assert!(!tick.copy);
        assert!(take_copies(&mut store, &human(), now).unwrap().is_none());
        let later = now + Duration::seconds(60);
        let due = mail_tick(store.connection(), "fenetre", later, later.date(), true).unwrap();
        assert!(due.copy);
        assert!(!due.send);
        let copies = take_copies(&mut store, &human(), later)
            .unwrap()
            .expect("copie à retenter");
        assert_eq!(copies.letters.len(), 1);
        assert_eq!(copies.letters[0].message.to_address, "camille@studio.test");
    }

    #[test]
    fn a_copy_without_a_date_or_without_a_host_is_not_retried() {
        let mut store = test_store("mail-copy-quiet");
        save_ready(&mut store);
        let now = OffsetDateTime::now_utc();
        let stamp = super::store::stamp(now).unwrap();
        insert_sent(&mut store, "historique", &stamp, None, None);
        let quiet = mail_tick(store.connection(), "fenetre", now, now.date(), true).unwrap();
        assert!(!quiet.copy);
        assert!(!quiet.send);

        insert_sent(&mut store, "immediate", &stamp, Some(&stamp), None);
        let soon = mail_tick(store.connection(), "fenetre", now, now.date(), true).unwrap();
        assert!(soon.copy);
        assert!(!soon.send);

        let mut custom = test_store("mail-copy-no-host");
        let Outcome::Applied(()) = Executor::new(&mut custom)
            .execute(
                &SaveMailAccount {
                    from_name: None,
                    from_address: "camille@studio.test".into(),
                    host: "smtp.exemple.test".into(),
                    port: 587,
                    tls: "starttls".into(),
                    username: "camille@studio.test".into(),
                    preset: "custom".into(),
                    imap_host: String::new(),
                    imap_port: 993,
                },
                &human(),
            )
            .unwrap()
        else {
            panic!("compte");
        };
        insert_sent(&mut custom, "sans-hote", &stamp, Some(&stamp), None);
        let nowhere = mail_tick(custom.connection(), "fenetre", now, now.date(), true).unwrap();
        assert!(!nowhere.copy);
    }

    #[test]
    fn a_reply_holds_the_relance_until_it_is_released() {
        let mut store = test_store("mail-hold");
        save_ready(&mut store);
        let today = Date::from_calendar_date(2026, Month::September, 5).unwrap();
        let subject = seed(&mut store, today);
        let FollowUpSubject::Opportunity(id) = subject else {
            panic!("dossier");
        };
        let blocked = |store: &crate::store::Store| {
            super::store::departure_blocked(store.connection(), subject, "marie@acme.test").unwrap()
        };
        assert!(!blocked(&store));
        let held = Executor::new(&mut store).execute(
            &HoldReply {
                opportunity_id: id.to_string(),
            },
            &human(),
        );
        assert!(matches!(held, Ok(Outcome::Applied(()))));
        assert!(blocked(&store));
        Executor::new(&mut store)
            .execute(&SetAutomaticSend { enabled: true }, &human())
            .unwrap();
        let now = at(5, 9, 0, 0);
        assert!(
            take_due(&mut store, &human(), "fenetre", now, today, true)
                .unwrap()
                .is_none()
        );
        let pending = Executor::new(&mut store)
            .execute(
                &ReleaseReplyHold {
                    opportunity_id: id.to_string(),
                },
                &agent(),
            )
            .unwrap();
        assert!(matches!(pending, Outcome::PendingConfirmation(_)));
        assert!(blocked(&store));
        Executor::new(&mut store)
            .execute(
                &ReleaseReplyHold {
                    opportunity_id: id.to_string(),
                },
                &human(),
            )
            .unwrap();
        assert!(!blocked(&store));
        // Relâchée, la relance de prospection redevient un geste à la main : l'envoi du jour ne
        // la prend toujours pas (ADR-0007, condition 1).
        assert!(
            take_due(&mut store, &human(), "fenetre", now, today, true)
                .unwrap()
                .is_none()
        );
    }

    fn mark_fault(store: &mut crate::store::Store, client_id: &str, status: AddressFault) {
        Executor::new(store)
            .execute(
                &MarkAddress {
                    client_id: client_id.to_string(),
                    address: "marie@acme.test".into(),
                    status,
                    message_id: Some("avis-1".into()),
                },
                &human(),
            )
            .unwrap();
    }

    fn fault_status(store: &crate::store::Store, client_id: &str) -> String {
        store
            .connection()
            .query_row(
                "SELECT status FROM address_fault WHERE client_id = ?1",
                [client_id],
                |row| row.get(0),
            )
            .unwrap()
    }

    #[test]
    fn a_failed_address_blocks_the_letter_until_it_is_confirmed() {
        let mut store = test_store("mail-dead");
        save_ready(&mut store);
        let today = Date::from_calendar_date(2026, Month::September, 5).unwrap();
        let (_, client_id) = seed_unpaid(&mut store, today);
        mark_fault(&mut store, &client_id, AddressFault::Probable);
        mark_fault(&mut store, &client_id, AddressFault::Failed);
        mark_fault(&mut store, &client_id, AddressFault::Probable);
        assert_eq!(fault_status(&store, &client_id), "failed");
        let refused = Executor::new(&mut store).execute(
            &ArmOutbound {
                kind: "letter".into(),
                anchor: None,
                to_address: "marie@acme.test".into(),
                subject: "Bonjour".into(),
                body: "Une ligne.".into(),
                delay_secs: 0,
                session_token: None,
                follow_subject: None,
                follow_subject_id: None,
                follow_cycle: None,
                follow_step: None,
                client_id: Some(client_id.clone()),
                in_reply_to: None,
                references: None,
            },
            &human(),
        );
        let Err(error) = refused else {
            panic!("l'adresse morte a été armée");
        };
        assert!(error.to_string().contains("ne reçoit pas"));
        Executor::new(&mut store)
            .execute(&SetAutomaticSend { enabled: true }, &human())
            .unwrap();
        let now = at(5, 9, 0, 0);
        assert!(
            take_due(&mut store, &human(), "fenetre", now, today, true)
                .unwrap()
                .is_none()
        );
        let pending = Executor::new(&mut store)
            .execute(
                &MarkAddress {
                    client_id: client_id.clone(),
                    address: "Marie@acme.test".into(),
                    status: AddressFault::Confirmed,
                    message_id: None,
                },
                &agent(),
            )
            .unwrap();
        assert!(matches!(pending, Outcome::PendingConfirmation(_)));
        mark_fault(&mut store, &client_id, AddressFault::Confirmed);
        let batch = take_due(&mut store, &human(), "fenetre", now, today, true)
            .unwrap()
            .expect("adresse confirmée");
        assert_eq!(batch.letters[0].message.to_address, "marie@acme.test");
        mark_fault(&mut store, &client_id, AddressFault::Failed);
        assert_eq!(fault_status(&store, &client_id), "failed");
        let entries = recent_audit_entries(store.connection(), 0, 40).unwrap();
        let marked = entries
            .iter()
            .find(|entry| entry.command_name == "mail.mark_address")
            .expect("marque");
        assert!(marked.command_json.contains("marie@acme.test"));
        assert!(!marked.command_json.contains("Une ligne"));
    }

    #[test]
    fn arming_a_reply_leaves_the_series_in_place() {
        let mut store = test_store("mail-reply-arm");
        save_ready(&mut store);
        let today = Date::from_calendar_date(2026, Month::September, 5).unwrap();
        let FollowUpSubject::Opportunity(id) = seed(&mut store, today) else {
            panic!("dossier");
        };
        let client_id: String = store
            .connection()
            .query_row(
                "SELECT client_id FROM opportunities WHERE id = ?1",
                [id.to_string()],
                |row| row.get(0),
            )
            .unwrap();
        Executor::new(&mut store)
            .execute(
                &ArmOutbound {
                    kind: "letter".into(),
                    anchor: Some(format!("opportunity:{id}")),
                    to_address: "marie@acme.test".into(),
                    subject: "Re: suite".into(),
                    body: "Je réponds.".into(),
                    delay_secs: 0,
                    session_token: None,
                    follow_subject: None,
                    follow_subject_id: None,
                    follow_cycle: None,
                    follow_step: None,
                    client_id: Some(client_id),
                    in_reply_to: None,
                    references: None,
                },
                &human(),
            )
            .unwrap();
        let (hold, next): (i64, String) = store
            .connection()
            .query_row(
                "SELECT reply_hold, next_action_at FROM opportunities WHERE id = ?1",
                [id.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(hold, 0);
        assert_eq!(next, "2026-09-05");
    }

    #[test]
    fn a_reply_armed_while_held_keeps_the_hold_and_the_date() {
        let mut store = test_store("mail-reply-held");
        save_ready(&mut store);
        let today = Date::from_calendar_date(2026, Month::September, 5).unwrap();
        let FollowUpSubject::Opportunity(id) = seed(&mut store, today) else {
            panic!("dossier");
        };
        let client_id: String = store
            .connection()
            .query_row(
                "SELECT client_id FROM opportunities WHERE id = ?1",
                [id.to_string()],
                |row| row.get(0),
            )
            .unwrap();
        store
            .connection()
            .execute(
                "UPDATE opportunities SET reply_hold = 1, next_action_at = '2026-09-20' WHERE id = ?1",
                [id.to_string()],
            )
            .unwrap();
        Executor::new(&mut store)
            .execute(
                &ArmOutbound {
                    kind: "letter".into(),
                    anchor: Some(format!("opportunity:{id}")),
                    to_address: "marie@acme.test".into(),
                    subject: "Re: suite".into(),
                    body: "Je réponds.".into(),
                    delay_secs: 0,
                    session_token: None,
                    follow_subject: None,
                    follow_subject_id: None,
                    follow_cycle: None,
                    follow_step: None,
                    client_id: Some(client_id),
                    in_reply_to: Some("<recu@exemple.test>".into()),
                    references: Some("<recu@exemple.test>".into()),
                },
                &human(),
            )
            .unwrap();
        let (hold, next): (i64, String) = store
            .connection()
            .query_row(
                "SELECT reply_hold, next_action_at FROM opportunities WHERE id = ?1",
                [id.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(hold, 1);
        assert_eq!(next, "2026-09-20");
        let (reply_to, refs): (Option<String>, Option<String>) = store
            .connection()
            .query_row(
                "SELECT in_reply_to, \"references\" FROM outbound_mail WHERE status = 'armed'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(reply_to.as_deref(), Some("<recu@exemple.test>"));
        assert_eq!(refs.as_deref(), Some("<recu@exemple.test>"));
    }

    fn insert_sent(
        store: &mut crate::store::Store,
        id: &str,
        when: &str,
        copy_at: Option<&str>,
        sent_copy: Option<&str>,
    ) {
        store
            .connection_mut()
            .execute(
                "INSERT INTO outbound_mail (
                    id, kind, status, from_address, to_address, subject, body, message_id,
                    send_after, created_at, updated_at, copy_at, sent_copy
                 ) VALUES (?1, 'trial', 'sent', 'camille@studio.test', 'marie@acme.test',
                           'Déjà', 'corps', ?2, ?3, ?3, ?3, ?4, ?5)",
                rusqlite::params![id, format!("<{id}@griffe.local>"), when, copy_at, sent_copy],
            )
            .unwrap();
    }
}
