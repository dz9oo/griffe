//! Habit HTML d'une lettre, et le texte qui reste quand le client n'affiche pas le HTML.
//! Aucune IO. Le corps stocké ne change pas : l'habit se calcule à l'envoi.

use super::model::LetterChrome;
use super::theme::LetterPalette;
use crate::domain::{display_phone, parse_email, tel_href};

/// Phrase sous la zone d'écriture. On lit l'adresse sans `?utm_…`. Le lien la garde.
pub const LINK_HINT: &str = "Une adresse suivie de ?utm_… se lit sans cette partie. Le lien la garde. \
Un navigateur peut la retirer en ouvrant la page.";

const SERIF: &str =
    "Georgia,'Iowan Old Style','Palatino Linotype',Palatino,'Times New Roman',serif";

/// Ce qu'il faut pour habiller une lettre. Le corps est le texte écrit, formule comprise.
pub struct LetterParts<'a> {
    /// Sujet, repris dans le titre du document.
    pub subject: &'a str,
    /// Texte de la lettre, tel qu'il part aussi en `text/plain`.
    pub body: &'a str,
    /// Couleur, métier, site, formule.
    pub chrome: &'a LetterChrome,
}

/// HTML de la lettre. Le texte seul reste le corps d'origine, avec les adresses entières.
#[must_use]
pub fn letter_html(letter: &LetterParts<'_>) -> String {
    let body = normalize(letter.body);
    let (prose, _) = peel_signature(&body, &letter.chrome.signature);
    let preheader = first_line(prose);
    let mut html = String::new();
    html.push_str("<!DOCTYPE html><html lang=\"fr\"><head><meta charset=\"utf-8\">");
    html.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">");
    html.push_str("<title>");
    html.push_str(&escape(letter.subject));
    html.push_str("</title></head>");
    html.push_str("<body style=\"margin:0;padding:0;background:");
    html.push_str(&letter.chrome.palette.margin);
    html.push_str(";\">");
    if !preheader.is_empty() {
        html.push_str("<div style=\"display:none;max-height:0;overflow:hidden;mso-hide:all;\">");
        html.push_str(&escape(preheader));
        html.push_str("</div>");
    }
    html.push_str(&letter_card(letter));
    html.push_str("</body></html>");
    html
}

/// La carte, marge comprise, sans le document. La fenêtre l'insère telle quelle.
#[must_use]
pub fn letter_card(letter: &LetterParts<'_>) -> String {
    let palette = &letter.chrome.palette;
    let body = normalize(letter.body);
    let (prose, signature) = peel_signature(&body, &letter.chrome.signature);
    let mut html = String::new();
    html.push_str(
        "<table role=\"presentation\" width=\"100%\" cellpadding=\"0\" cellspacing=\"0\" style=\"background:",
    );
    html.push_str(&palette.margin);
    html.push_str(
        ";border-collapse:collapse;\"><tr><td align=\"center\" style=\"padding:32px 16px;\">",
    );
    html.push_str(
        "<table role=\"presentation\" width=\"560\" cellpadding=\"0\" cellspacing=\"0\" style=\"width:100%;max-width:560px;background:",
    );
    html.push_str(&palette.paper);
    html.push_str(";border-collapse:collapse;\"><tr><td style=\"padding:32px 28px;\">");
    html.push_str("<div style=\"margin:0;\">");
    prose_blocks(&mut html, prose, &palette.ink, &palette.link);
    html.push_str("</div>");
    if let Some(signature) = signature {
        signature_block(&mut html, signature, palette);
    }
    html.push_str("</td></tr></table></td></tr></table>");
    html
}

/// Ajoute la formule quand le texte ne l'a pas déjà.
/// Une ligne qui n'est que le jeton `<signature>` ou `{{signature}}` est cette
/// place : elle disparaît. Une formule vide n'ajoute rien.
#[must_use]
pub fn close_letter(body: &str, signature: &str) -> String {
    let signature = normalize(signature).trim().to_string();
    let body = without_signature_tokens(&normalize(body));
    if signature.is_empty() || signature_in_body(body.trim(), &signature) {
        return body;
    }
    let trimmed = body.trim();
    if trimmed.is_empty() {
        signature
    } else {
        format!("{trimmed}\n\n{signature}")
    }
}

/// Une ligne entière qui ne porte que le jeton de formule, pas une mention au milieu d'une phrase.
fn signature_token_line(line: &str) -> bool {
    matches!(line.trim(), "<signature>" | "{{signature}}")
}

/// Retire ces lignes. Le reste du texte, y compris une formule déjà écrite, ne bouge pas.
/// Les blancs que le retrait crée se replient. Un texte sans ce jeton revient tel quel.
fn without_signature_tokens(body: &str) -> String {
    if !body.lines().any(signature_token_line) {
        return body.to_string();
    }
    let lines: Vec<&str> = body.lines().collect();
    let mut kept: Vec<&str> = Vec::with_capacity(lines.len());
    let mut index = 0;
    while index < lines.len() {
        if !signature_token_line(lines[index]) {
            kept.push(lines[index]);
            index += 1;
            continue;
        }
        while index < lines.len() && signature_token_line(lines[index]) {
            index += 1;
        }
        let prev_blank = kept.last().is_some_and(|line| line.trim().is_empty());
        let next_blank = lines.get(index).is_some_and(|line| line.trim().is_empty());
        if prev_blank && next_blank {
            index += 1;
        }
    }
    let start = kept
        .iter()
        .position(|line| !line.trim().is_empty())
        .unwrap_or(kept.len());
    let end = kept
        .iter()
        .rposition(|line| !line.trim().is_empty())
        .map_or(start, |at| at + 1);
    kept[start..end].join("\n")
}

/// Le même texte, avec chaque adresse de suivi écrite sans ses paramètres `utm_`.
/// Lecture à part. Dans la page, le lien garde l'adresse entière et le texte la montre sans ces paramètres.
#[must_use]
pub fn readable_links(text: &str) -> String {
    let mut out = String::new();
    for piece in pieces(&normalize(text)) {
        match piece {
            Piece::Gap(gap) => out.push_str(&gap),
            Piece::Url(url) => out.push_str(&without_utm(&url)),
        }
    }
    out
}

/// La formule, dans la même encre et le même serif que la lettre. Un mail, un
/// numéro ou une adresse, seuls sur leur ligne, restent cliquables, sans
/// soulignement, dans la couleur des liens. La première ligne de texte est un peu
/// plus présente.
fn signature_block(html: &mut String, signature: &str, palette: &LetterPalette) {
    let lines: Vec<&str> = signature.lines().map(str::trim).collect();
    let Some(start) = lines.iter().position(|line| !line.is_empty()) else {
        return;
    };
    let end = lines
        .iter()
        .rposition(|line| !line.is_empty())
        .map_or(start, |index| index + 1);
    let lines = &lines[start..end];
    html.push_str("<div style=\"margin:20px 0 0;font-family:");
    html.push_str(SERIF);
    html.push_str(";font-size:16px;line-height:1.25;color:");
    html.push_str(&palette.ink);
    html.push_str(";\">");
    let mut named = false;
    let mut need_break = false;
    for line in lines {
        if line.is_empty() {
            html.push_str(
                "<span style=\"display:block;height:0.35em;line-height:0.35em;\">&nbsp;</span>",
            );
            need_break = false;
            continue;
        }
        if need_break {
            html.push_str("<br>");
        }
        need_break = true;
        let strong =
            !named && whole_url(line).is_none() && !whole_email(line) && tel_href(line).is_none();
        if strong {
            named = true;
            html.push_str("<span style=\"font-weight:600;font-size:17px;\">");
            signature_content(html, line, palette);
            html.push_str("</span>");
        } else {
            signature_content(html, line, palette);
        }
    }
    html.push_str("</div>");
}

fn signature_content(html: &mut String, line: &str, palette: &LetterPalette) {
    if let Some(url) = whole_url(line) {
        html.push_str(&anchor(&url, &link_label(&url), &palette.link));
    } else if whole_email(line) {
        html.push_str(&anchor(&format!("mailto:{line}"), line, &palette.link));
    } else if let Some(href) = tel_href(line) {
        html.push_str(&anchor(&href, &display_phone(line), &palette.link));
    } else {
        linked_line(html, line, &palette.link);
    }
}

fn whole_url(line: &str) -> Option<String> {
    let line = line.trim();
    if !(line.starts_with("https://") || line.starts_with("http://"))
        || line.chars().any(char::is_whitespace)
    {
        return None;
    }
    let chars: Vec<char> = line.chars().collect();
    let (url, next) = take_url(&chars, 0);
    let trailing = chars[next..]
        .iter()
        .all(|ch| matches!(ch, '.' | ',' | ';' | ':' | '!' | '?' | ')' | ']'));
    (!url.is_empty() && trailing).then_some(url)
}

fn whole_email(line: &str) -> bool {
    parse_email(line).is_ok()
}

fn signature_in_body(body: &str, signature: &str) -> bool {
    if body == signature {
        return true;
    }
    if let Some(rest) = body.strip_suffix(signature) {
        return rest.is_empty() || rest.ends_with('\n');
    }
    body.contains(&format!("\n{signature}\n"))
}

fn prose_blocks(html: &mut String, text: &str, text_ink: &str, link_ink: &str) {
    let mut started = false;
    for para in text.split("\n\n") {
        if para.trim().is_empty() {
            continue;
        }
        if started {
            html.push_str("<p style=\"margin:16px 0 0;font-family:");
        } else {
            html.push_str("<p style=\"margin:0;font-family:");
        }
        started = true;
        html.push_str(SERIF);
        html.push_str(";font-size:16px;line-height:1.55;color:");
        html.push_str(text_ink);
        html.push_str(";\">");
        let mut first_line = true;
        for line in para.split('\n') {
            if !first_line {
                html.push_str("<br>");
            }
            first_line = false;
            linked_line(html, line, link_ink);
        }
        html.push_str("</p>");
    }
}

fn linked_line(html: &mut String, line: &str, ink: &str) {
    for piece in pieces(line) {
        match piece {
            Piece::Gap(gap) => html.push_str(&escape(&gap)),
            Piece::Url(url) => html.push_str(&anchor(&url, &link_label(&url), ink)),
        }
    }
}

fn anchor(href: &str, label: &str, ink: &str) -> String {
    let mut out = String::new();
    out.push_str("<a href=\"");
    out.push_str(&escape(href));
    out.push_str("\" style=\"color:");
    out.push_str(ink);
    out.push_str(";text-decoration:none;\">");
    out.push_str(&escape(label));
    out.push_str("</a>");
    out
}

fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn first_line(text: &str) -> &str {
    text.lines()
        .find(|line| !line.trim().is_empty())
        .map_or("", str::trim)
}

fn peel_signature<'a>(body: &'a str, signature: &str) -> (&'a str, Option<&'a str>) {
    let signature = signature.trim();
    if signature.is_empty() {
        return (body, None);
    }
    let trimmed = body.trim_end();
    let Some(head) = trimmed.strip_suffix(signature) else {
        return (body, None);
    };
    let signature_in_body = &trimmed[head.len()..];
    (head.trim_end(), Some(signature_in_body))
}

/// Liant sans chasse, collé après `://` dans le texte d'un lien suivi.
const GLUE: char = '\u{2060}';

/// Texte du lien. L'adresse se lit sans les paramètres `utm_`.
///
/// Quand cette lecture diffère de la cible, [`GLUE`] suit `://`.
/// Il n'a ni chasse ni coupure. Le client de messagerie ne prend plus le
/// texte pour une autre adresse, et le clic garde les paramètres.
fn link_label(url: &str) -> String {
    let shown = without_utm(url);
    if shown == url {
        return shown;
    }
    if let Some(rest) = shown.strip_prefix("https://") {
        format!("https://{GLUE}{rest}")
    } else if let Some(rest) = shown.strip_prefix("http://") {
        format!("http://{GLUE}{rest}")
    } else {
        shown
    }
}

/// Adresse affichée : le même lien, sans les paramètres dont le nom commence par `utm_`.
fn without_utm(url: &str) -> String {
    let (main, fragment) = match url.split_once('#') {
        Some((main, fragment)) => (main, Some(fragment)),
        None => (url, None),
    };
    let Some((path, query)) = main.split_once('?') else {
        return url.to_string();
    };
    let kept: Vec<&str> = query
        .split('&')
        .filter(|part| !part.is_empty())
        .filter(|part| {
            let name = part.split_once('=').map_or(*part, |(name, _)| name);
            !name.to_ascii_lowercase().starts_with("utm_")
        })
        .collect();
    let mut label = path.to_string();
    if !kept.is_empty() {
        label.push('?');
        label.push_str(&kept.join("&"));
    }
    if let Some(fragment) = fragment {
        label.push('#');
        label.push_str(fragment);
    }
    label
}

enum Piece {
    Gap(String),
    Url(String),
}

fn pieces(text: &str) -> Vec<Piece> {
    let chars: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    let mut index = 0;
    let mut gap_at = 0;
    while index < chars.len() {
        if url_at(&chars, index) {
            if gap_at < index {
                found.push(Piece::Gap(chars[gap_at..index].iter().collect()));
            }
            let (url, next) = take_url(&chars, index);
            found.push(Piece::Url(url));
            index = next;
            gap_at = index;
        } else {
            index += 1;
        }
    }
    if gap_at < chars.len() {
        found.push(Piece::Gap(chars[gap_at..].iter().collect()));
    }
    found
}

fn url_at(chars: &[char], index: usize) -> bool {
    let scheme = starts_at(chars, index, "https://") || starts_at(chars, index, "http://");
    if !scheme {
        return false;
    }
    index == 0 || chars[index - 1].is_whitespace() || !chars[index - 1].is_ascii_alphanumeric()
}

fn starts_at(chars: &[char], index: usize, prefix: &str) -> bool {
    let mut rest = chars.iter().skip(index).copied();
    prefix.chars().all(|expected| rest.next() == Some(expected))
}

fn take_url(chars: &[char], index: usize) -> (String, usize) {
    let mut end = index;
    while end < chars.len() {
        let ch = chars[end];
        if ch.is_whitespace() || matches!(ch, '<' | '>' | '"' | '\'') {
            break;
        }
        end += 1;
    }
    while end > index
        && matches!(
            chars[end - 1],
            '.' | ',' | ';' | ':' | '!' | '?' | ')' | ']'
        )
    {
        end -= 1;
    }
    (chars[index..end].iter().collect(), end)
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{close_letter, letter_html, link_label, readable_links, without_utm};
    use crate::mail::{LetterChrome, LetterPalette, LetterParts};

    const TRACKED: &str = "https://atelier.example/conformite?utm_source=mairie&utm_medium=email&utm_campaign=valvert-essai";

    #[test]
    fn a_tracking_address_is_read_without_its_utm_parameters() {
        assert_eq!(without_utm(TRACKED), "https://atelier.example/conformite");
        assert_eq!(
            without_utm("https://atelier.example/doc?page=2&utm_source=email&x=1#part"),
            "https://atelier.example/doc?page=2&x=1#part"
        );
        assert_eq!(
            without_utm("https://atelier.example/conformite"),
            "https://atelier.example/conformite"
        );
        let sentence = format!("Le dossier est là : {TRACKED}.");
        let read = readable_links(&sentence);
        assert!(read.contains("https://atelier.example/conformite."));
        assert!(!read.contains("utm_"));
        assert_eq!(
            link_label("https://atelier.example/conformite"),
            "https://atelier.example/conformite"
        );
        assert_eq!(
            link_label(TRACKED),
            "https://\u{2060}atelier.example/conformite"
        );
    }

    #[test]
    fn the_html_keeps_the_full_address_and_escapes_the_prose() {
        let chrome = LetterChrome {
            palette: LetterPalette::clair(),
            metier: "Ingénieur logiciel".into(),
            site: "https://atelier.example".into(),
            signature: "Bien à vous,\nCamille".into(),
        };
        let body = format!(
            "Bonjour,\n\nLe dossier : {TRACKED}.\n\n<script>alert(1)</script>\n\nBien à vous,\nCamille"
        );
        let html = letter_html(&LetterParts {
            subject: "Conformité",
            body: &body,
            chrome: &chrome,
        });
        let linked = "https://atelier.example/conformite?utm_source=mairie&amp;utm_medium=email&amp;utm_campaign=valvert-essai";
        let label = link_label(TRACKED);
        assert!(html.contains(&format!("href=\"{linked}\"")));
        assert!(html.contains(&format!(">{label}</a>")));
        assert!(!html.contains(&format!(">{linked}</a>")));
        assert!(!label.contains("utm_"));
        assert!(html.contains("&lt;script&gt;"));
        assert!(!html.contains("<script>"));
        assert!(!html.contains("<img"));
        assert!(!html.contains("@import"));
        assert!(!html.contains("Ingénieur logiciel"));
        assert!(html.contains("#f6f0e4"));
        assert!(html.contains("#8a3e24"));
        assert!(html.contains("#2c2418"));
        assert!(!html.contains("#3e6b34"));
        assert!(!html.contains("https://atelier.example</a>"));
        assert!(html.contains("text-decoration:none"));
        assert!(!html.contains("text-decoration:underline"));
        assert!(!html.contains("font-size:22px"));
        assert_eq!(html.matches("Camille").count(), 1);
        assert_eq!(html.matches("Bien à vous").count(), 1);
        assert!(html.contains("Bonjour"));
    }

    #[test]
    fn the_formula_closes_once_and_its_lines_become_links() {
        let signature = "\
Nicolas COLLIER
Ingénieur logiciel indépendant
hello@atelier.example
06 39 98 12 34
https://atelier.example/conformite?utm_source=mairie&utm_medium=email&utm_campaign=valvert-essai";
        let closed = close_letter("Bonjour Camille,\n\nLe dossier avance.", signature);
        assert!(closed.ends_with(signature));
        assert_eq!(close_letter(&closed, signature), closed);
        assert_eq!(close_letter("Bonjour.", ""), "Bonjour.");

        let chrome = LetterChrome {
            palette: LetterPalette::sauge(),
            metier: "Ingénieur logiciel indépendant".into(),
            site: "https://atelier.example/conformite".into(),
            signature: signature.into(),
        };
        let html = letter_html(&LetterParts {
            subject: "Essai",
            body: &closed,
            chrome: &chrome,
        });
        assert_eq!(html.matches("Nicolas COLLIER").count(), 1);
        assert!(!html.contains("font-size:22px"));
        assert_eq!(html.matches("Ingénieur logiciel indépendant").count(), 1);
        assert_eq!(html.matches("atelier.example/conformite").count(), 2);
        assert!(html.contains("href=\"mailto:hello@atelier.example\""));
        assert!(html.contains("href=\"tel:+33639981234\""));
        assert!(html.contains(">06 39 98 12 34</a>"));
        let linked = "https://atelier.example/conformite?utm_source=mairie&amp;utm_medium=email&amp;utm_campaign=valvert-essai";
        let label = link_label(TRACKED);
        assert!(html.contains(&format!("href=\"{linked}\"")));
        assert!(html.contains(&format!(">{label}</a>")));
        assert!(!html.contains(&format!(">{linked}</a>")));
        assert!(!label.contains("utm_"));
        assert!(html.contains("#1e6b45"));
        assert!(html.contains("#e5eee6"));
        assert!(!html.contains("#9f3218"));
        assert!(!html.contains("text-transform:uppercase"));
        assert!(html.contains("text-decoration:none"));
        assert!(!html.contains("text-decoration:underline"));
        assert!(html.contains("font-weight:600"));
        assert!(html.contains("line-height:1.25"));
        assert!(!html.contains("margin:4px 0 0"));
        assert!(!html.contains("color:#0000ee"));
        let middle = format!("Avant.\n\n{signature}\n\nAprès.");
        assert_eq!(close_letter(&middle, signature), middle);
    }

    #[test]
    fn a_whole_line_signature_token_becomes_the_formula_once() {
        let signature = "\
Nicolas COLLIER
Ingénieur logiciel indépendant
hello@atelier.example
06 39 98 12 34
https://atelier.example";
        let prose = "Bonjour,\n\nLe site de la mairie.";
        for token in ["<signature>", "{{signature}}", "  <signature>  "] {
            let closed = close_letter(&format!("{prose}\n\n{token}"), signature);
            assert_eq!(closed, format!("{prose}\n\n{signature}"));
            assert_eq!(close_letter(&closed, signature), closed);
            assert!(!closed.contains("<signature>"));
            assert!(!closed.contains("{{signature}}"));
        }
        assert_eq!(close_letter("<signature>", signature), signature);
        assert_eq!(
            close_letter(&format!("{prose}\r\n\r\n<signature>\r\n"), signature),
            format!("{prose}\n\n{signature}")
        );
        assert_eq!(close_letter(&format!("{prose}\n\n<signature>"), ""), prose);
        assert_eq!(
            close_letter("A\n\n\nB\n\n<signature>", signature),
            format!("A\n\n\nB\n\n{signature}")
        );

        let mention = "La ligne voir <signature> reste dans le texte.";
        let with_mention = close_letter(mention, signature);
        assert!(with_mention.starts_with(mention));
        assert!(with_mention.ends_with(signature));
        assert_eq!(with_mention.matches("<signature>").count(), 1);

        let already = format!("{prose}\n\n<signature>\n\n{signature}");
        assert_eq!(
            close_letter(&already, signature),
            format!("{prose}\n\n{signature}")
        );
        let between = format!("Avant.\n\n{{{{signature}}}}\n\nAprès.\n\n{signature}");
        assert_eq!(
            close_letter(&between, signature),
            format!("Avant.\n\nAprès.\n\n{signature}")
        );

        let chrome = LetterChrome {
            palette: LetterPalette::clair(),
            metier: "Ingénieur logiciel indépendant".into(),
            site: "https://atelier.example".into(),
            signature: signature.into(),
        };
        let html = letter_html(&LetterParts {
            subject: "Mairie",
            body: &close_letter(&format!("{prose}\n\n<signature>"), signature),
            chrome: &chrome,
        });
        assert_eq!(html.matches("Nicolas COLLIER").count(), 1);
        assert!(!html.contains("&lt;signature&gt;"));
        assert!(!html.contains("{{signature}}"));
        assert!(html.contains("Le site de la mairie."));
    }

    #[test]
    fn javascript_and_a_glued_word_stay_text() {
        let read = readable_links("voir javascript:alert(1) et voirhttps://atelier.example/x");
        assert!(read.contains("javascript:alert(1)"));
        assert!(read.contains("voirhttps://atelier.example/x"));
        assert!(!read.contains("href"));
    }
}
