//! Chapitre Le courrier. Un panneau pour le serveur, puis la formule, l'essai, les images, l'envoi du jour.

use griffe_core::app::AppError;
use griffe_core::mail::{
    KeptScope, LetterChrome, LetterParts, MailPreset, MailProfile, OutboundView, TrialLetter,
    close_letter, custom_sheet, letter_html, own_sheet_note, profile, selected_id, sheet_choices,
};
use griffe_core::store::Store;
use maud::{Markup, html};
use time::OffsetDateTime;

use crate::layout::ViewId;
use crate::views::gens::depart_markup;

pub struct CourrierForm {
    pub from_name: String,
    pub from_address: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub preset: String,
    pub imap_host: String,
    pub error: Option<String>,
    pub notice: Option<String>,
    /// Texte posté quand l'enregistrement de la formule a échoué.
    pub signature: Option<String>,
    /// Vrai quand les champs du serveur viennent d'un envoi refusé.
    pub redisplay: bool,
    /// Lignes retapées. Absentes : la liste enregistrée.
    pub kept_lines: Option<Vec<String>>,
    /// `listed` ou `all`, quand le formulaire des adresses est rejoué.
    pub address_scope: Option<String>,
}

pub fn page(store: &Store, form: Option<&CourrierForm>) -> Result<Markup, AppError> {
    let account = profile(store.connection())?;
    let pause = griffe_core::mail::hourly_pause(store.connection(), OffsetDateTime::now_utc())?;
    let letter = match form.and_then(|item| item.signature.as_deref()) {
        Some(signature) => griffe_core::mail::trial_with_closing(store.connection(), signature)?,
        None => griffe_core::mail::trial_letter(store.connection())?,
    };
    let depart = griffe_core::mail::outbound_for_anchor(
        store.connection(),
        "essai",
        OffsetDateTime::now_utc(),
    )?;
    let stored = griffe_core::mail::kept_addresses(store.connection())?;
    let kept = shown_addresses(form, &stored);
    Ok(markup(
        &account,
        form,
        pause,
        &letter,
        depart.as_ref(),
        &kept,
    ))
}

fn shown_addresses(form: Option<&CourrierForm>, stored: &[String]) -> Vec<String> {
    let posted = form.and_then(|item| item.kept_lines.clone());
    let mut lines = posted.clone().unwrap_or_else(|| stored.to_vec());
    if lines.is_empty() {
        lines.push(String::new());
        return lines;
    }
    if posted.is_none()
        && lines.len() < griffe_core::mail::KEPT_ADDRESS_CAP
        && lines.last().is_some_and(|line| !line.trim().is_empty())
    {
        lines.push(String::new());
    }
    lines
}

fn markup(
    account: &MailProfile,
    form: Option<&CourrierForm>,
    pause: bool,
    letter: &TrialLetter,
    depart: Option<&OutboundView>,
    kept: &[String],
) -> Markup {
    let posted = form.filter(|item| item.redisplay);
    let from_name = posted.map_or(account.from_name.as_str(), |item| item.from_name.as_str());
    let from_address = posted.map_or(account.from_address.as_str(), |item| {
        item.from_address.as_str()
    });
    let host = posted.map_or(account.host.as_str(), |item| item.host.as_str());
    let username = posted.map_or(account.username.as_str(), |item| item.username.as_str());
    let preset = posted.map_or(account.preset, |item| MailPreset::parse(&item.preset));
    let port = posted.map_or(account.port, |item| item.port);
    let imap_host = posted.map_or(account.imap_host.as_str(), |item| item.imap_host.as_str());
    let icloud = preset == MailPreset::Icloud;
    let signature = form
        .and_then(|item| item.signature.as_deref())
        .unwrap_or(account.signature.as_str());
    let mut chrome = LetterChrome::from_profile(account);
    chrome.signature = signature.to_string();
    let known = !from_address.trim().is_empty();
    let sheet_open = !known || form.is_some_and(|item| item.redisplay);
    let other_id = !username.trim().is_empty() && username.trim() != from_address.trim();
    let copies = !imap_host.trim().is_empty();
    let address_choice = form
        .and_then(|item| item.address_scope.as_deref())
        .filter(|value| *value == "all" || *value == "listed")
        .unwrap_or(if account.kept_scope == KeptScope::All {
            "all"
        } else {
            "listed"
        });
    let account_readable = account.ready && account.copy_target().is_some();

    html! {
        div class="letter courrier-desk reglages-desk" data-view=(ViewId::Societe.slug()) {
            (back())
            p class="lede" { (lede(account)) }
            @if let Some(form) = form {
                @if let Some(error) = &form.error {
                    p class="mast-note" role="status" { (error) }
                }
                @if let Some(notice) = &form.notice {
                    p class="mast-note" role="status" { (notice) }
                }
            }
            @if pause {
                p class="prose" { "Trop de lettres cette heure. Celles qui restent attendent." }
            }
            div class="courrier-board" {
            article class="reglages-card courrier-read" {
                    p class="courrier-kicker" { "Une lettre d'essai. Le prénom est fictif." }
                    div id="letter-card" {
                        (card_column(
                            &letter.subject,
                            from_name,
                            from_address,
                            &letter.body,
                            &chrome,
                        ))
                    }
                    (sheet_choice(account))
                    form class="courrier-send" {
                        div class="field" {
                            label for="to" { "Vers" }
                            input id="to" name="to" type="text" value=(from_address) autocomplete="email";
                        }
                        (depart_markup(
                            "/societe/courrier",
                            depart,
                            None,
                            "Envoyer l'essai",
                            depart.map(|item| item.to_address.as_str()),
                        ))
                    }
            }
            div class="courrier-side" {
            form class="reglages-card courrier-formula courrier-block" hx-post="/societe/courrier/signature" hx-target="#content" hx-push-url="true" {
                    h3 class="panel-title" { "Ce qui ferme la lettre" }
                    p class="field-help" {
                        "Ces lignes ferment chaque lettre. On les écrit ici une fois. Par exemple : Ingénieur logiciel indépendant, sur sa ligne. Un mail, un numéro ou une adresse, seuls sur leur ligne, restent cliquables. Une adresse suivie de ?utm_… se lit sans cette partie. Le lien la garde."
                    }
                    div class="field" {
                        label for="signature" { "La formule" }
                        textarea id="signature" name="signature" rows="5"
                                 hx-post="/societe/courrier/apercu"
                                 hx-trigger="input changed delay:600ms"
                                 hx-target="#letter-card"
                                 hx-swap="innerHTML"
                                 hx-push-url="false" { (signature) }
                    }
                    div class="row-actions" {
                        button class="seal" type="submit" { "Enregistrer" }
                    }
            }
            section class="reglages-card courrier-account courrier-block" {
                h3 class="panel-title" { "D'où elles partent" }
                @if known {
                    (account_line(from_name, from_address, preset, host, account))
                }
                details class="courrier-sheet" open[sheet_open] {
                    summary class="quiet" { @if known { "Modifier" } @else { "Le serveur" } }
                    (probe_line(account))
                    p class="probe-wait" { "Griffe joint le serveur…" }
                    form class="serveur" action="/societe/courrier" method="post"
                         hx-post="/societe/courrier" hx-target="#content" hx-push-url="true"
                         hx-disabled-elt="find button" {
                        div class="courrier-grid" {
                            div class="field" {
                                label for="from_name" { "Nom affiché" }
                                input id="from_name" name="from_name" type="text" value=(from_name) autocomplete="name";
                            }
                            div class="field" {
                                label for="from_address" { "L'adresse qui signe" }
                                input id="from_address" name="from_address" type="text" value=(from_address) autocomplete="email";
                            }
                        }
                        details class="courrier-fold" open[other_id] {
                            summary { "Autre identifiant" }
                            div class="field" {
                                label for="username" { "L'identifiant du serveur" }
                                input id="username" name="username" type="text" value=(username) autocomplete="off";
                            }
                        }
                        fieldset class="word-choice" {
                            legend { "Serveur" }
                            div class="word-choice-row" {
                                label {
                                    input type="radio" name="preset" value="icloud" checked[icloud];
                                    "iCloud"
                                }
                                label {
                                    input type="radio" name="preset" value="custom" checked[!icloud];
                                    "un autre"
                                }
                            }
                        }
                        div class="serveur-icloud" {
                            p class="prose" {
                                "iCloud, port 587. L'identifiant est cette adresse. Le mot de passe est un mot de passe d'application. "
                                a href="https://account.apple.com" { "Le compte Apple" }
                                " le crée. Griffe lit ce compte. Les adresses, plus bas, disent lesquelles. Rien n'est lu avant ce choix. La copie part dans Envoyés."
                            }
                        }
                        div class="serveur-custom" {
                            div class="courrier-grid" {
                                div class="field" {
                                    label for="host" { "Hôte" }
                                    input id="host" name="host" type="text" value=(host) autocomplete="off";
                                }
                                fieldset class="word-choice" {
                                    legend { "Port" }
                                    div class="word-choice-row" {
                                        label {
                                            input type="radio" name="port" value="587" checked[port != 465];
                                            "587"
                                        }
                                        label {
                                            input type="radio" name="port" value="465" checked[port == 465];
                                            "465"
                                        }
                                    }
                                }
                            }
                            details class="courrier-fold" open[copies] {
                                summary { "Le serveur des lettres" }
                                div class="field" {
                                    label for="imap_host" { "Hôte" }
                                    input id="imap_host" name="imap_host" type="text" value=(imap_host) autocomplete="off";
                                }
                                input type="hidden" name="imap_port" value="993";
                                p class="prose" {
                                    "Griffe s'y relie en chiffré, port 993. Il y lit les lettres, et il y dépose la copie des lettres parties. Vide, rien n'est lu, et la copie n'est pas déposée."
                                }
                            }
                        }
                        div class="courrier-secret" {
                            div class="field" {
                                label for="secret" { "Mot de passe du serveur" }
                                input id="secret" name="secret" type="password" autocomplete="new-password"
                                      aria-label="Mot de passe du serveur";
                            }
                            button class="seal" type="submit" { "Enregistrer et essayer la liaison" }
                        }
                        p class="prose" {
                            @if account.has_secret {
                                "Un mot de passe est dans le coffre. Laisser le champ vide le garde. La page ne le réécrit pas."
                            } @else {
                                "Il reste dans le coffre chiffré. La page ne le réécrit pas."
                            }
                        }
                    }
                    @if account.has_secret {
                        form hx-post="/societe/courrier/retirer" hx-target="#content" hx-push-url="true" {
                            div class="row-actions" {
                                button class="quiet" type="submit" { "Retirer le mot de passe" }
                            }
                        }
                    }
                }
            }
            (address_card(kept, address_choice, account.kept_scope, account_readable))
            div id="releve" class="reglages-card courrier-block" {
                h3 class="panel-title" { "La relève" }
                p class="prose" {
                    @if account.kept_scope == KeptScope::Pending {
                        "La relève attend les adresses."
                    } @else {
                        "Pendant que le coffre est ouvert, Griffe relève ce compte. "
                        (griffe_core::mail::releve_cadence(account.releve_every_secs))
                    }
                }
                form hx-post="/societe/courrier/releve" hx-target="#content" {
                    fieldset class="word-choice" {
                        legend { "Période" }
                        div class="word-choice-row" {
                            (releve_choice(account.releve_every_secs, 60, "1 minute"))
                            (releve_choice(account.releve_every_secs, 180, "3 minutes"))
                            (releve_choice(account.releve_every_secs, 900, "15 minutes"))
                            (releve_choice(account.releve_every_secs, 1_800, "30 minutes"))
                        }
                    }
                    div class="row-actions" {
                        button class="seal" type="submit" { "Régler la relève" }
                    }
                }
            }
            div id="images" class="reglages-card courrier-block" {
                h3 class="panel-title" { "Les images distantes" }
                p class="prose" {
                    "Celles qui viennent d'un autre serveur. Les afficher permet à l'expéditeur de savoir que la lettre a été ouverte. Celles qui sont jointes à la lettre restent."
                }
                p class="prose" { (image_sentence(account.block_remote)) }
                form hx-post="/societe/courrier/images" hx-target="#content" {
                    div class="row-actions" {
                        @if account.block_remote {
                            input type="hidden" name="allowed" value="1";
                            button class="quiet" type="submit" { "Les afficher" }
                        } @else {
                            input type="hidden" name="allowed" value="0";
                            button class="seal" type="submit" { "Ne plus les charger" }
                        }
                    }
                }
            }
            div class="reglages-card courrier-jour courrier-block" {
                h3 class="panel-title" { "L'envoi du jour" }
                p class="prose" {
                    "Pendant que le coffre est ouvert, Griffe envoie les relances d'impayé dont la date prévue est aujourd'hui. Une lettre d'hier reste un geste à la main, une lettre de prospection aussi."
                }
                p class="prose" { (auto_sentence(account.auto_send)) }
                form hx-post="/societe/courrier/automatique" hx-target="#content" {
                    div class="row-actions" {
                        @if account.auto_send {
                            input type="hidden" name="enabled" value="0";
                            button class="quiet" type="submit" { "Couper l'envoi du jour" }
                        } @else {
                            input type="hidden" name="enabled" value="1";
                            button class="seal" type="submit" { "Activer l'envoi du jour" }
                        }
                    }
                }
            }
            }
            }
        }
    }
}

/// La carte et son sujet. L'aperçu remplace ce bloc sans enregistrer.
pub fn preview_card(store: &Store, signature: &str) -> Result<Markup, AppError> {
    let account = profile(store.connection())?;
    let letter = griffe_core::mail::trial_with_closing(store.connection(), signature)?;
    let mut chrome = LetterChrome::from_profile(&account);
    chrome.signature = signature.to_string();
    Ok(card_column(
        &letter.subject,
        &account.from_name,
        &account.from_address,
        &letter.body,
        &chrome,
    ))
}

fn address_card(lines: &[String], choice: &str, saved: KeptScope, readable: bool) -> Markup {
    let room = lines.len() < griffe_core::mail::KEPT_ADDRESS_CAP;
    let actions_row = lines.len() + 1;
    let listed = choice != "all";
    html! {
        div id="adresses" class="reglages-card courrier-block" {
            h3 class="panel-title" { "Les adresses" }
            p class="prose" {
                (address_sentence(saved))
                @if !readable {
                    " La relève attend aussi le serveur."
                }
            }
            p class="field-help" {
                "L'adresse se compare telle quelle. Une variante avec + ne compte pas."
            }
            form id="adresses-form" class="address-board" hx-post="/societe/courrier/adresses" hx-target="#content" {
                fieldset class="word-choice" {
                    legend { "Ce qui est lu" }
                    div class="word-choice-row" {
                        label {
                            input type="radio" name="scope" value="listed" checked[listed];
                            "Ces adresses"
                        }
                        label {
                            input type="radio" name="scope" value="all" checked[!listed];
                            "Tout le compte"
                        }
                    }
                }
                div class="address-listed" {
                    @for (index, address) in lines.iter().enumerate() {
                        input type="text" inputmode="email" name="address" value=(address)
                              autocomplete="off" spellcheck="false"
                              aria-label=(format!("Adresse {}", index + 1))
                              style=(format!("grid-row: {}", index + 1));
                    }
                    div class="row-actions address-actions" style=(format!("grid-row: {actions_row}")) {
                        button class="seal" type="submit" name="intent" value="garder" { "Garder ces adresses" }
                        @if room {
                            button class="quiet" type="submit" name="intent" value="ajouter" { "Une autre" }
                        }
                    }
                    @for (index, address) in lines.iter().enumerate() {
                        @if !address.trim().is_empty() {
                            button class="quiet address-remove" type="submit" name="intent"
                                    value=(format!("retirer:{index}"))
                                    aria-label=(format!("Retirer l'adresse {}", index + 1))
                                    style=(format!("grid-row: {}", index + 1)) { "Retirer" }
                        }
                    }
                }
                div class="address-all" {
                    div class="row-actions" {
                        button class="seal" type="submit" name="intent" value="garder" { "Lire tout le compte" }
                    }
                }
            }
        }
    }
}

fn address_sentence(saved: KeptScope) -> &'static str {
    match saved {
        KeptScope::Pending => "Rien n'est lu tant que ce choix n'est pas gardé.",
        KeptScope::Listed => {
            "Griffe ne relève que celles-ci, reçues et envoyées. Une autre adresse quitte le coffre à la relève."
        }
        KeptScope::All => "Tout le compte est lu.",
    }
}

fn sheet_choice(account: &MailProfile) -> Markup {
    let sheet = custom_sheet();
    let selected = selected_id(account.link_ink, &sheet);
    let note = own_sheet_note(&sheet, selected);
    html! {
        div class="sheet-note" {
            fieldset class="word-choice" {
                legend { "La feuille" }
                div class="word-choice-row" {
                    @for choice in sheet_choices(&sheet) {
                        label class=(if choice.own { "sheet-own" } else { "" }) {
                            @if choice.selectable {
                                input type="radio" name="ink" value=(choice.id)
                                      checked[choice.id == selected]
                                      hx-post="/societe/courrier/apparence"
                                      hx-trigger="change"
                                      hx-target="#content"
                                      hx-vals=(format!("{{\"ink\":\"{}\"}}", choice.id))
                                      hx-push-url="true";
                            } @else {
                                input type="radio" name="ink" value=(choice.id) disabled;
                            }
                            @if let Some(swatch) = &choice.swatch {
                                span class="sheet-swatch" style=(format!("background:{swatch}")) {}
                            }
                            (choice.label)
                            @if choice.own && choice.label != "Votre feuille" {
                                span class="sheet-own-mark" { "votre feuille" }
                            }
                        }
                    }
                }
            }
            @if let Some(note) = &note {
                p class=(if note.readable { "sheet-status" } else { "sheet-status is-bad" }) {
                    (note.sentence)
                }
            }
            p class="field-help" {
                @if note.is_some() {
                    "Les cinq lignes sont dans "
                    a href="/aide/courrier"
                      hx-get="/aide/courrier"
                      hx-target="#content"
                      hx-push-url="true"
                      hx-swap="innerHTML" { "l'aide" }
                    "."
                } @else {
                    "Une autre feuille peut venir d'un fichier sur cette machine. "
                    a href="/aide/courrier"
                      hx-get="/aide/courrier"
                      hx-target="#content"
                      hx-push-url="true"
                      hx-swap="innerHTML" { "L'aide dit comment." }
                }
            }
        }
    }
}

/// Sujet, puis la page telle qu'elle part. L'atelier ne la repeint pas.
///
/// Le bloc de l'iframe est vide exprès. Maud n'écrit `</iframe>` que pour un
/// élément qui a un bloc. Sans cette fermeture, le navigateur prend tout le
/// chapitre pour le repli de la lettre et le cache.
fn card_column(
    subject: &str,
    from_name: &str,
    from_address: &str,
    body: &str,
    chrome: &LetterChrome,
) -> Markup {
    let text = close_letter(body, &chrome.signature);
    let document = letter_html(&LetterParts {
        subject,
        body: &text,
        chrome,
    });
    let name = from_name.trim();
    let address = from_address.trim();
    let shown = if name.is_empty() { address } else { name };
    let extra = if !name.is_empty() && !address.is_empty() && address != name {
        address
    } else {
        ""
    };
    html! {
        div class="mail-pane" {
            div class="mail-head" {
                @if !shown.is_empty() {
                    p class="mail-from" { (shown) }
                }
                @if !extra.is_empty() {
                    p class="mail-addr" { (extra) }
                }
                @if !subject.trim().is_empty() {
                    p class="mail-subject" { (subject) }
                }
            }
            div class="letter-stage" {
                iframe class="letter-frame" title="La lettre telle qu'elle part" srcdoc=(document) {}
            }
        }
    }
}

fn account_line(
    name: &str,
    address: &str,
    preset: MailPreset,
    host: &str,
    account: &MailProfile,
) -> Markup {
    let server = if preset == MailPreset::Icloud {
        "iCloud".to_string()
    } else if host.trim().is_empty() {
        "un autre".to_string()
    } else {
        host.to_string()
    };
    html! {
        p class="courrier-account-line" {
            @if !name.trim().is_empty() {
                span { (name) }
                " · "
            }
            span { (address) }
            " · "
            span { (server) }
            " · "
            (liaison(account))
        }
    }
}

fn liaison(account: &MailProfile) -> Markup {
    if let Some(probe) = &account.probe {
        let class = if probe.ok { "probe-ok" } else { "probe-bad" };
        return html! { span class=(class) { (probe.detail) } };
    }
    if !account.has_secret && !account.from_address.is_empty() {
        return html! { span class="probe-bad" { "Le mot de passe manque." } };
    }
    html! { span { "La liaison n'a pas été essayée." } }
}

fn probe_line(account: &MailProfile) -> Markup {
    if let Some(probe) = &account.probe {
        let class = if probe.ok {
            "probe-status probe-ok"
        } else {
            "probe-status probe-bad"
        };
        let mark = if probe.ok { "✓" } else { "✗" };
        return html! {
            p class=(class) role="status" { (mark) " " (probe.detail) }
        };
    }
    if !account.has_secret && !account.from_address.is_empty() {
        return html! {
            p class="probe-status probe-bad" role="status" { "✗ Le mot de passe manque." }
        };
    }
    if account.ready {
        return html! {
            p class="probe-status" role="status" { "La liaison n'a pas été essayée." }
        };
    }
    html! {}
}

fn lede(account: &MailProfile) -> &'static str {
    if !account.ready {
        "Pas encore branché. Les brouillons continuent de s'ouvrir dans le client mail."
    } else if account.auto_send {
        "Prêt, envoi du jour. Les relances d'impayé prévues aujourd'hui partent pendant que le coffre est ouvert."
    } else {
        "Prêt, à la main. Envoyer, sur une lettre, la fait partir."
    }
}

pub fn subtitle(account: &MailProfile) -> &'static str {
    if !account.ready {
        "pas encore branché"
    } else if account.auto_send {
        "prêt, envoi du jour"
    } else {
        "prêt, à la main"
    }
}

fn releve_choice(current: u64, seconds: u64, word: &str) -> Markup {
    let minutes = seconds / 60;
    html! {
        label {
            input type="radio" name="minutes" value=(minutes) checked[current == seconds];
            (word)
        }
    }
}

fn image_sentence(blocked: bool) -> &'static str {
    if blocked {
        "Elles ne se chargent pas."
    } else {
        "Elles se chargent."
    }
}

fn auto_sentence(enabled: bool) -> &'static str {
    if enabled {
        "L'envoi du jour est actif."
    } else {
        "L'envoi du jour est éteint."
    }
}

fn back() -> Markup {
    html! {
        a class="back" href="/societe"
          hx-get="/societe" hx-target="#content" hx-push-url="true" hx-swap="innerHTML" {
            "← La société"
        }
    }
}
