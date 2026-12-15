[... earlier output omitted: 550 lines, 17667 characters dropped from the start ...]
    conn: &Connection,
    session_token: &str,
    now: &str,
    hour_ago: &str,
) -> Result<Vec<String>, AppError> {
    let sent: i64 = conn.query_row(
        "SELECT COUNT(*) FROM outbound_mail WHERE status = 'sent' AND updated_at >= ?1",
        [hour_ago],
        |row| row.get(0),
    )?;
    let room = HOURLY_CAP.saturating_sub(sent);
    if room <= 0 {
        return Ok(Vec::new());
    }
    let mut stmt = conn.prepare(
        "SELECT id FROM outbound_mail
         WHERE status = 'armed' AND send_after <= ?1
           AND (session_token IS NULL OR session_token = ?2)
         ORDER BY send_after
         LIMIT ?3",
    )?;
    let ids: Vec<String> = stmt
        .query_map(params![now, session_token, room], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    let mut claimed = Vec::new();
    for id in ids {
        if !refresh_destination(conn, &id, now)? {
            continue;
        }
        let updated = conn.execute(
            "UPDATE outbound_mail
             SET status = 'held', copy_at = ?2, updated_at = ?2
             WHERE id = ?1 AND status = 'armed'",
            params![id, now],
        )?;
        if updated == 1 {
            claimed.push(id);
        }
    }
    Ok(claimed)
}

/// Passe une lettre tenue à l'envoi. `false` : elle a été annulée entre-temps.
pub(super) fn commit_outbound(conn: &Connection, id: &str, now: &str) -> Result<bool, AppError> {
    let updated = conn.execute(
        "UPDATE outbound_mail SET status = 'sending', updated_at = ?2
         WHERE id = ?1 AND status = 'held'",
        params![id, now],
    )?;
    Ok(updated == 1)
}

/// Une lettre tenue dont le processus a disparu ne repart pas.
pub(super) fn abandon_held(conn: &Connection, now: &str) -> Result<(), AppError> {
    conn.execute(
        "UPDATE outbound_mail
         SET status = 'cancelled', error = 'restée', updated_at = ?1
         WHERE status = 'held'",
        [now],
    )?;
    Ok(())
}

/// Relit le courriel de la fiche pour une relance. Une lettre sans fiche garde
/// l'adresse saisie. `false` : la lettre est marquée échouée, elle ne part pas.
fn refresh_destination(conn: &Connection, id: &str, now: &str) -> Result<bool, AppError> {
    let row: Option<(Option<String>, String)> = conn
        .query_row(
            "SELECT client_id, recipient FROM outbound_mail WHERE id = ?1 AND status = 'armed'",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((client_id, recipient)) = row else {
        return Ok(false);
    };
    let Some(client_id) = client_id.filter(|value| !value.is_empty()) else {
        return Ok(true);
    };
    let kind = LetterRecipient::parse(&recipient).unwrap_or_default();
    let Some(email) = channel_address(conn, &client_id, kind)? else {
        mark_failed(conn, id, MISSING_ADDRESS, now)?;
        return Ok(false);
    };
    conn.execute(
        "UPDATE outbound_mail SET to_address = ?2 WHERE id = ?1 AND status = 'armed'",
        params![id, email],
    )?;
    Ok(true)
}

fn inferred_recipient(
    conn: &Connection,
    client_id: Option<&str>,
    to_address: &str,
) -> Result<LetterRecipient, AppError> {
    let Some(client_id) = client_id.filter(|value| !value.is_empty()) else {
        return Ok(LetterRecipient::Switchboard);
    };
    let Some(channels) = load_channels(conn, client_id)? else {
        return Ok(LetterRecipient::Switchboard);
    };
    Ok(infer_letter_recipient(&channels, to_address))
}

fn channel_address(
    conn: &Connection,
    client_id: &str,
    kind: LetterRecipient,
) -> Result<Option<String>, AppError> {
    let Some(channels) = load_channels(conn, client_id)? else {
        return Ok(None);
    };
    Ok(letter_address(&channels, kind).map(ToOwned::to_owned))
}

fn load_channels(
    conn: &Connection,
    client_id: &str,
) -> Result<Option<crate::domain::FicheChannels>, AppError> {
    let Ok(id) = client_id.parse() else {
        return Ok(None);
    };
    let Some(client) = crate::clients::client_by_id(conn, id)? else {
        return Ok(None);
    };
    let contact = crate::clients::correspondent(conn, id)?;
    Ok(Some(fiche_channels(
        &client.name,
        client.switchboard_email.as_deref(),
        contact.as_ref().map_or("", |person| person.name.as_str()),
        contact.as_ref().and_then(|person| person.email.as_deref()),
    )))
}

pub(super) fn load_batch(
    conn: &Connection,
    ids: &[String],
) -> Result<Option<SubmissionBatch>, AppError> {
    let current = profile(conn)?;
    if !current.ready {
        return Err(MailError::Incomplete.into());
    }
    let Some(secret) = load_secret(conn)? else {
        return Err(MailError::Incomplete.into());
    };
    let mut letters = Vec::new();
    for id in ids {
        if let Some(letter) = load_ready(conn, id)? {
            letters.push(letter);
        }
    }
    if letters.is_empty() {
        return Ok(None);
    }
    let imap = current.copy_target();
    Ok(Some(SubmissionBatch {
        endpoint: SmtpEndpoint {
            host: current.host,
            port: current.port,
            tls: current.tls,
            username: current.username,
        },
        secret,
        imap,
        letters,
    }))
}

fn load_ready(conn: &Connection, id: &str) -> Result<Option<ReadyLetter>, AppError> {
    load_letter(conn, id, "held")
}

fn load_letter(conn: &Connection, id: &str, status: &str) -> Result<Option<ReadyLetter>, AppError> {
    let row = conn
        .query_row(
            "SELECT id, from_name, from_address, to_address, subject, body, message_id, copy_at,
                    in_reply_to, \"references\"
             FROM outbound_mail WHERE id = ?1 AND status = ?2",
            params![id, status],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, Option<String>>(7)?,
                    row.get::<_, Option<String>>(8)?,
                    row.get::<_, Option<String>>(9)?,
                ))
            },
        )
        .optional()?;
    let Some((
        id,
        from_name,
        from_address,
        to_address,
        subject,
        text,
        message_id,
        copy_at,
        in_reply_to,
        references,
    )) = row
    else {
        return Ok(None);
    };
    let at = copy_at
        .as_deref()
        .and_then(|value| OffsetDateTime::parse(value, &Rfc3339).ok())
        .unwrap_or_else(OffsetDateTime::now_utc);
    let chrome = LetterChrome::from_profile(&profile(conn)?);
    let text = super::present::close_letter(&text, &chrome.signature);
    Ok(Some(ReadyLetter {
        id,
        message: OutboundMessage {
            from_name,
            from_address,
            to_address,
            subject,
            text,
            chrome,
            message_id,
            at,
            in_reply_to,
            references,
        },
    }))
}

pub(super) struct FollowLink {
    pub subject: FollowUpSubject,
    pub subject_line: String,
    pub body: String,
}

pub(super) fn follow_link(conn: &Connection, id: &str) -> Result<Option<FollowLink>, AppError> {
    let row: Option<(Option<String>, Option<String>, String, String)> = conn
        .query_row(
            "SELECT follow_subject, follow_subject_id, subject, body FROM outbound_mail WHERE id = ?1",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .optional()?;
    let Some((kind, raw_id, subject_line, body)) = row else {
        return Err(MailError::Missing.into());
    };
    let Some(kind) = kind else {
        return Ok(None);
    };
    let Some(raw_id) = raw_id else {
        return Ok(None);
    };
    let subject = match kind.as_str() {
        "opportunity" => {
            FollowUpSubject::Opportunity(raw_id.parse().map_err(|_| MailError::Missing)?)
        }
        "invoice" => FollowUpSubject::Invoice(raw_id.parse().map_err(|_| MailError::Missing)?),
        _ => return Ok(None),
    };
    Ok(Some(FollowLink {
        subject,
        subject_line,
        body,
    }))
}

pub(super) fn mark_sent(
    conn: &Connection,
    id: &str,
    response: &str,
    now: &str,
) -> Result<(), AppError> {
    let updated = conn.execute(
        "UPDATE outbound_mail
         SET status = 'sent', smtp_response = ?2, error = NULL, updated_at = ?3
         WHERE id = ?1 AND status = 'sending'",
        params![id, response, now],
    )?;
    if updated == 0 {
        return Err(MailError::Missing.into());
    }
    Ok(())
}

pub(super) fn note(conn: &Connection, id: &str, message: &str) -> Result<(), AppError> {
    conn.execute(
        "UPDATE outbound_mail SET error = ?2 WHERE id = ?1",
        params![id, message],
    )?;
    Ok(())
}

pub(super) fn mark_failed(
    conn: &Connection,
    id: &str,
    message: &str,
    now: &str,
) -> Result<(), AppError> {
    conn.execute(
        "UPDATE outbound_mail
         SET status = 'failed', error = ?2, updated_at = ?3
         WHERE id = ?1 AND status IN ('sending', 'held', 'armed', 'uncertain', 'failed')",
        params![id, message, now],
    )?;
    Ok(())
}

pub(super) fn resolve(conn: &Connection, id: &str, sent: bool, now: &str) -> Result<(), AppError> {
    let status = if sent { "sent" } else { "failed" };
    let error = if sent {
        None
    } else {
        Some("Elle n'est pas partie.")
    };
    let updated = conn.execute(
        "UPDATE outbound_mail SET status = ?2, error = ?3, updated_at = ?4
         WHERE id = ?1 AND status = 'uncertain'",
        params![id, status, error, now],
    )?;
    if updated == 0 {
        return Err(MailError::NotWaiting.into());
    }
    Ok(())
}

struct StoredLetter {
    kind: String,
    anchor: Option<String>,
    to_address: String,
    session_token: Option<String>,
    subject: String,
    body: String,
    follow_subject: Option<String>,
    follow_subject_id: Option<String>,
    follow_cycle: Option<String>,
    follow_step: Option<String>,
    client_id: Option<String>,
    recipient: String,
    status: String,
    in_reply_to: Option<String>,
    references: Option<String>,
}

pub(super) fn retry(
    conn: &Connection,
    id: &str,
    now: &str,
    send_after: &str,
    session_token: Option<&str>,
) -> Result<String, AppError> {
    let row = conn
        .query_row(
            "SELECT kind, anchor, to_address, session_token, subject, body,
                follow_subject, follow_subject_id, follow_cycle, follow_step, client_id,
                recipient, status, in_reply_to, \"references\"
         FROM outbound_mail WHERE id = ?1",
            [id],
            |row| {
                Ok(StoredLetter {
                    kind: row.get(0)?,
                    anchor: row.get(1)?,
                    to_address: row.get(2)?,
                    session_token: row.get(3)?,
                    subject: row.get(4)?,
                    body: row.get(5)?,
                    follow_subject: row.get(6)?,
                    follow_subject_id: row.get(7)?,
                    follow_cycle: row.get(8)?,
                    follow_step: row.get(9)?,
                    client_id: row.get(10)?,
                    recipient: row.get(11)?,
                    status: row.get(12)?,
                    in_reply_to: row.get(13)?,
                    references: row.get(14)?,
                })
            },
        )
        .optional()?;
    let Some(letter) = row else {
        return Err(MailError::Missing.into());
    };
    if letter.status != "failed" && letter.status != "uncertain" {
        return Err(MailError::NotWaiting.into());
    }
    let kind = LetterRecipient::parse(&letter.recipient).unwrap_or_default();
    let to_address = if let Some(client_id) = letter
        .client_id
        .as_deref()
        .filter(|value| !value.is_empty())
    {
        channel_address(conn, client_id, kind)?.ok_or(MailError::MissingAddress)?
    } else {
        letter.to_address
    };
    conn.execute(
        "UPDATE outbound_mail SET status = 'failed', updated_at = ?2
         WHERE id = ?1 AND status = 'uncertain'",
        params![id, now],
    )?;
    let token = session_token
        .map(ToString::to_string)
        .or(letter.session_token);
    insert_letter(
        conn,
        &NewLetter {
            kind: letter.kind,
            anchor: letter.anchor,
            to_address,
            subject: letter.subject,
            body: letter.body,
            send_after: send_after.to_string(),
            session_token: token,
            follow_subject: letter.follow_subject,
            follow_subject_id: letter.follow_subject_id,
            follow_cycle: letter.follow_cycle,
            follow_step: letter.follow_step,
            client_id: letter.client_id,
            recipient: Some(kind),
            in_reply_to: letter.in_reply_to,
            references: letter.references,
        },
        now,
    )
}

/// Vrai si l'envoi du jour peut poster seul la relance de ce dossier.
///
/// Condition 1 de l'ADR-0007 (acceptée le 15/12/2026) : tant que la base légale de la prospection
/// n'est pas confirmée, aucune série de prospection ne part sans un geste de l'utilisateur. Seules
/// les relances de facture impayée partent seules ; une lettre de prospection se prépare, s'arme
/// et s'engage à la main, comme une lettre en retard. Ce garde est dans le code et non dans un
/// réglage : le lever demande une décision du mainteneur et une nouvelle version.
///
/// Règle métier `R-COU-04` du guide du développeur.
pub(super) const fn sends_by_itself(subject: FollowUpSubject) -> bool {
    matches!(subject, FollowUpSubject::Invoice(_))
}

pub(super) fn enroll(
    conn: &Connection,
    today: Date,
    now: &str,
    session_token: &str,
) -> Result<(), AppError> {
    let current = profile(conn)?;
    if !current.auto_send || !current.ready {
        return Ok(());
    }
    let cards = follow_up_queue(conn, today)?;
    for card in cards {
        if card.status != CardStatus::Due || !sends_by_itself(card.subject) {
            continue;
        }
        let Some(to) = card.contact_email.filter(|value| !value.is_empty()) else {
            continue;
        };
        let Some(subject) = card
            .preview_subject
            .filter(|value| !value.trim().is_empty())
        else {
            continue;
        };
        let Some(body) = card.preview_body.filter(|value| !value.trim().is_empty()) else {
            continue;
        };
        let Some(step) = card.step_key else {
            continue;
        };
        let (follow_subject, follow_id) = match card.subject {
            FollowUpSubject::Opportunity(id) => ("opportunity", id.to_string()),
            FollowUpSubject::Invoice(id) => ("invoice", id.to_string()),
        };
        let events = events_for(conn, card.subject)?;
        let cycle = entered_cycle_key(&events);
        if follow_open(conn, follow_subject, &follow_id, &cycle, &step)? {
            continue;
        }
        let client_id = follow_client_id(conn, card.subject)?;
        if departure_blocked(conn, card.subject, &to)? {
            continue;
        }
        match insert_letter(
            conn,
            &NewLetter {
                kind: "follow_up".to_string(),
                anchor: Some(format!("{follow_subject}:{follow_id}")),
                to_address: to,
                subject,
                body,
                send_after: now.to_string(),
                session_token: Some(session_token.to_string()),
                follow_subject: Some(follow_subject.to_string()),
                follow_subject_id: Some(follow_id),
                follow_cycle: Some(cycle),
                follow_step: Some(step),
                client_id,
                recipient: None,
                in_reply_to: None,
                references: None,
            },
            now,
        ) {
            Ok(_) => {}
            Err(error) if duplicate_letter(&error) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

fn duplicate_letter(error: &AppError) -> bool {
    matches!(
        error,
        AppError::Sqlite(rusqlite::Error::SqliteFailure(code, _))
            if code.code == rusqlite::ErrorCode::ConstraintViolation
    )
}

fn follow_client_id(
    conn: &Connection,
    subject: FollowUpSubject,
) -> Result<Option<String>, AppError> {
    let (sql, id) = match subject {
        FollowUpSubject::Opportunity(id) => (
            "SELECT client_id FROM opportunities WHERE id = ?1",
            id.to_string(),
        ),
        FollowUpSubject::Invoice(id) => (
            "SELECT client_id FROM invoices WHERE id = ?1",
            id.to_string(),
        ),
    };
    conn.query_row(sql, [id], |row| row.get(0))
        .optional()
        .map_err(AppError::from)
}

/// Vrai si la relance de ce dossier est retenue, ou si l'adresse est en échec certain.
pub(super) fn departure_blocked(
    conn: &Connection,
    subject: FollowUpSubject,
    address: &str,
) -> Result<bool, AppError> {
    if let FollowUpSubject::Opportunity(id) = subject
        && reply_held(conn, &id.to_string())?
    {
        return Ok(true);
    }
    let client_id = follow_client_id(conn, subject)?;
    address_blocked(conn, client_id.as_deref(), address)
}

pub(super) fn reply_held(conn: &Connection, opportunity_id: &str) -> Result<bool, AppError> {
    let held: Option<i64> = conn
        .query_row(
            "SELECT reply_hold FROM opportunities WHERE id = ?1",
            [opportunity_id],
            |row| row.get(0),
        )
        .optional()?;
    Ok(held == Some(1))
}

pub(super) fn set_reply_hold(
    conn: &Connection,
    opportunity_id: &str,
    held: bool,
) -> Result<(), AppError> {
    let updated = conn.execute(
        "UPDATE opportunities SET reply_hold = ?1 WHERE id = ?2",
        params![i64::from(u8::from(held)), opportunity_id],
    )?;
    if updated == 0 {
        return Err(MailError::Dossier.into());
    }
    Ok(())
}

pub(super) fn address_blocked(
    conn: &Connection,
    client_id: Option<&str>,
    address: &str,
) -> Result<bool, AppError> {
    let blocked = if let Some(client_id) = client_id {
        conn.query_row(
            "SELECT EXISTS(
                SELECT 1 FROM address_fault
                WHERE client_id = ?1 AND address = ?2 AND status = 'failed'
            )",
            params![client_id, address],
            |row| row.get(0),
        )?
    } else {
        conn.query_row(
            "SELECT EXISTS(
                SELECT 1 FROM address_fault WHERE address = ?1 AND status = 'failed'
            )",
            [address],
            |row| row.get(0),
        )?
    };
    Ok(blocked)
}

pub(super) fn mark_address(
    conn: &Connection,
    client_id: &str,
    address: &str,
    status: &str,
    message_id: Option<&str>,
) -> Result<(), AppError> {
    let current: Option<String> = conn
        .query_row(
            "SELECT status FROM address_fault WHERE client_id = ?1 AND address = ?2",
            params![client_id, address],
            |row| row.get(0),
        )
        .optional()?;
    if status == "probable" && matches!(current.as_deref(), Some("failed" | "confirmed")) {
        return Ok(());
    }
    conn.execute(
        "INSERT INTO address_fault (client_id, address, status, message_id)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(client_id, address) DO UPDATE SET
            status = excluded.status,
            message_id = excluded.message_id",
        params![client_id, address, status, message_id],
    )?;
    Ok(())
}

/// Pose le rattachement. Une ligne déjà écrite par un humain n'est pas
/// reprise par le relevé automatique.
pub(super) fn file_message(
    conn: &Connection,
    message_id: &str,
    client_id: &str,
    opportunity_id: Option<&str>,
    source: &str,
) -> Result<(), AppError> {
    let existing: Option<String> = conn
        .query_row(
            "SELECT source FROM mail_filing WHERE message_id = ?1",
            [message_id],
            |row| row.get(0),
        )
        .optional()?;
    if source == "auto" && existing.is_some() {
        return Ok(());
    }
    let known: i64 = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM clients WHERE id = ?1)",
        [client_id],
        |row| row.get(0),
    )?;
    if known == 0 {
        return Err(MailError::Fiche.into());
    }
    if let Some(opportunity_id) = opportunity_id {
        let owner: Option<String> = conn
            .query_row(
                "SELECT client_id FROM opportunities WHERE id = ?1",
                [opportunity_id],
                |row| row.get(0),
            )
            .optional()?;
        if owner.as_deref() != Some(client_id) {
            return Err(MailError::Dossier.into());
        }
    }
    conn.execute(
        "INSERT INTO mail_filing (message_id, client_id, opportunity_id, source)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(message_id) DO UPDATE SET
            client_id = excluded.client_id,
            opportunity_id = excluded.opportunity_id,
            source = excluded.source",
        params![message_id, client_id, opportunity_id, source],
    )?;
    Ok(())
}

pub(super) fn filing_source(
    conn: &Connection,
    message_id: &str,
) -> Result<Option<String>, AppError> {
    conn.query_row(
        "SELECT source FROM mail_filing WHERE message_id = ?1",
        [message_id],
        |row| row.get(0),
    )
    .optional()
    .map_err(AppError::from)
}

/// Attente avant de retenter un dépôt manqué. L'horloge de la fenêtre passe
/// chaque seconde : sans ce délai, elle frapperait le serveur en boucle.
const COPY_RETRY: Duration = Duration::seconds(60);

pub(super) fn load_copies(
    conn: &Connection,
    now: OffsetDateTime,
) -> Result<Option<SubmissionBatch>, AppError> {
    let current = profile(conn)?;
    if current.copy_target().is_none() || !current.ready {
        return Ok(None);
    }
    let Some(secret) = load_secret(conn)? else {
        return Ok(None);
    };
    let due = stamp(now - COPY_RETRY)?;
    let mut stmt = conn.prepare(
        "SELECT id FROM outbound_mail
         WHERE status = 'sent'
           AND copy_at IS NOT NULL
           AND (
                sent_copy IS NULL
                OR (sent_copy = 'failed' AND updated_at <= ?1)
           )
         ORDER BY updated_at
         LIMIT 20",
    )?;
    let ids: Vec<String> = stmt
        .query_map(params![due], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    let mut letters = Vec::new();
    for id in ids {
        if let Some(letter) = load_letter(conn, &id, "sent")? {
            letters.push(letter);
        }
    }
    if letters.is_empty() {
        return Ok(None);
    }
    let imap = current.copy_target();
    Ok(Some(SubmissionBatch {
        endpoint: SmtpEndpoint {
            host: current.host,
            port: current.port,
            tls: current.tls,
            username: current.username,
        },
        secret,
        imap,
        letters,
    }))
}

pub(super) fn record_copy(
    conn: &Connection,
    id: &str,
    status: &str,
    detail: Option<&str>,
    username: Option<&str>,
    now: &str,
) -> Result<(), AppError> {
    let updated = conn.execute(
        "UPDATE outbound_mail
         SET sent_copy = ?2, sent_copy_error = ?3, updated_at = ?4
         WHERE id = ?1 AND status = 'sent'",
        params![id, status, detail, now],
    )?;
    if updated == 0 {
        return Err(MailError::Missing.into());
    }
    if status == "saved"
        && let Some(username) = username.filter(|value| !value.is_empty())
    {
        remember_username(conn, username)?;
    }
    Ok(())
}

fn follow_open(
    conn: &Connection,
    kind: &str,
    id: &str,
    cycle: &str,
    step: &str,
) -> Result<bool, AppError> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM outbound_mail
         WHERE follow_subject = ?1 AND follow_subject_id = ?2
           AND follow_cycle = ?3 AND follow_step = ?4
           AND status IN ('armed', 'held', 'sending', 'sent', 'uncertain')",
        params![kind, id, cycle, step],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

pub(super) fn departing_anchors(conn: &Connection) -> Result<Vec<String>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT DISTINCT anchor FROM outbound_mail
          WHERE status IN ('armed', 'held', 'sending')
            AND anchor <> ''",
    )?;
    let rows = stmt.query_map([], |row| row.get(0))?;
    rows.collect::<Result<Vec<_>, _>>().map_err(AppError::from)
}

pub(super) fn for_anchor(
    conn: &Connection,
    anchor: &str,
    now: OffsetDateTime,
) -> Result<Option<OutboundView>, AppError> {
    let recent = stamp(now - Duration::minutes(2))?;
    let row = conn
        .query_row(
            "SELECT id, status, subject, to_address, error, send_after
             FROM outbound_mail
             WHERE anchor = ?1 AND (
               status IN ('armed', 'held', 'sending', 'failed', 'uncertain')
               OR (status = 'sent' AND updated_at >= ?2)
             )
             ORDER BY created_at DESC LIMIT 1",
            params![anchor, recent],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    row.get::<_, String>(5)?,
                ))
            },
        )
        .optional()?;
    let Some((id, status, subject, to_address, error, send_after)) = row else {
        return Ok(None);
    };
    let seconds_left = OffsetDateTime::parse(&send_after, &Rfc3339)
        .map_or(0, |due| (due - now).whole_seconds().clamp(0, 5));
    Ok(Some(OutboundView {
        id,
        status: OutboundStatus::parse(&status),
        subject,
        to_address,
        error,
        seconds_left,
    }))
}

pub(super) fn mail_tick(
    conn: &Connection,
    session_token: &str,
    now: OffsetDateTime,
    today: Date,
    release_stale: bool,
) -> Result<MailTick, AppError> {
    let now_stamp = stamp(now)?;
    let send_busy: bool = conn.query_row(
        "SELECT
            EXISTS(SELECT 1 FROM outbound_mail WHERE status = 'sending')
            OR EXISTS(SELECT 1 FROM outbound_mail WHERE status = 'held')
            OR EXISTS(
                SELECT 1 FROM outbound_mail
                WHERE status = 'armed' AND send_after <= ?1
                  AND (session_token IS NULL OR session_token = ?2)
            )
            OR (?3 AND EXISTS(
                SELECT 1 FROM outbound_mail
                WHERE status = 'armed'
                  AND session_token IS NOT NULL
                  AND session_token != ?2
            ))",
        params![now_stamp, session_token, release_stale],
        |row| row.get(0),
    )?;
    let account = profile(conn)?;
    let copy = if account.copy_target().is_some() {
        let due = stamp(now - COPY_RETRY)?;
        conn.query_row(
            "SELECT EXISTS(
                SELECT 1 FROM outbound_mail
                WHERE status = 'sent'
                  AND copy_at IS NOT NULL
                  AND (
                        sent_copy IS NULL
                        OR (sent_copy = 'failed' AND updated_at <= ?1)
                  )
            )",
            [due],
            |row| row.get(0),
        )?
    } else {
        false
    };
    let mut send = send_busy;
    if !send && account.auto_send && account.ready {
        for card in follow_up_queue(conn, today)? {
            if card.status != CardStatus::Due || !sends_by_itself(card.subject) {
                continue;
            }
            if card.contact_email.as_ref().is_none_or(String::is_empty) {
                continue;
            }
            if card
                .preview_subject
                .as_ref()
                .is_none_or(|value| value.trim().is_empty())
            {
                continue;
            }
            if card
                .preview_body
                .as_ref()
                .is_none_or(|value| value.trim().is_empty())
            {
                continue;
            }
            let Some(step) = card.step_key.as_deref() else {
                continue;
            };
            let (kind, id) = match card.subject {
                FollowUpSubject::Opportunity(id) => ("opportunity", id.to_string()),
                FollowUpSubject::Invoice(id) => ("invoice", id.to_string()),
            };
            let cycle = entered_cycle_key(&events_for(conn, card.subject)?);
            let Some(address) = card.contact_email.as_deref() else {
                continue;
            };
            if departure_blocked(conn, card.subject, address)? {
                continue;
            }
            if !follow_open(conn, kind, &id, &cycle, step)? {
                send = true;
                break;
            }
        }
    }
    Ok(MailTick { send, copy })
}

pub(super) fn hourly_pause(conn: &Connection, now: OffsetDateTime) -> Result<bool, AppError> {
    let ago = hour_ago(now)?;
    let paused: bool = conn.query_row(
        "SELECT
            (SELECT COUNT(*) FROM outbound_mail WHERE status = 'sent' AND updated_at >= ?1) >= ?2
            AND EXISTS (SELECT 1 FROM outbound_mail WHERE status = 'armed')",
        params![ago, HOURLY_CAP],
        |row| row.get(0),
    )?;
    Ok(paused)
}

pub(super) fn day_notes(conn: &Connection, today: Date) -> Result<Vec<String>, AppError> {
    let prefix = today.to_string();
    let mut stmt = conn.prepare(
        "SELECT status, subject, error FROM outbound_mail
         WHERE substr(updated_at, 1, 10) = ?1
           AND (
             status IN ('sent', 'failed', 'uncertain')
             OR (status = 'cancelled' AND error = 'restée')
           )
         ORDER BY updated_at DESC
         LIMIT 8",
    )?;
    let rows = stmt.query_map(params![prefix], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<String>>(2)?,
        ))
    })?;
    let mut notes = Vec::new();
    for row in rows {
        let (status, subject, _) = row?;
        let line = match status.as_str() {
            "sent" => format!("« {subject} » est partie."),
            "failed" => format!("« {subject} » n'est pas partie."),
            "uncertain" => format!("« {subject} » : Griffe ne sait pas si elle est partie."),
            "cancelled" => "Une lettre est restée.".to_string(),
            _ => continue,
        };
        notes.push(line);
    }
    Ok(notes)
}

pub(super) fn stamp(now: OffsetDateTime) -> Result<String, AppError> {
    Ok(now.to_offset(UtcOffset::UTC).format(&Rfc3339)?)
}

pub(super) fn hour_ago(now: OffsetDateTime) -> Result<String, AppError> {
    stamp(now - Duration::hours(1))
}

fn optional_text(value: &str) -> Option<&str> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then_some(trimmed)
}
