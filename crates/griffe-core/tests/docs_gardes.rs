//! Gardes transverses de la documentation.
//!
//! - Les chemins et les liens relatifs cités par les documents de la racine et de premier
//!   niveau de `docs/` existent dans le dépôt.
//! - Aucune donnée qui ressemble à une donnée réelle n'entre dans `docs/` : adresse hors domaine réservé, téléphone hors des racines de fiction,
//!   SIREN, SIRET ou IBAN valide qui n'est pas déjà une donnée d'exemple du code, jeton,
//!   identifiant Notion. Les règles sont celles de la section « Données d'exemple »
//!   d'`AGENTS.md`.
//!
//! Un échec nomme le fichier, la ligne et le genre de donnée, jamais la valeur : le journal de
//! la CI est public. Les fichiers sont lus à l'exécution, sans `include_str!`.

use std::path::{Path, PathBuf};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|err| panic!("{} illisible : {err}", path.display()))
}

fn relative(path: &Path) -> String {
    path.strip_prefix(repo())
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}

/// Les `*.md` d'un dossier, sans descendre dans les sous-dossiers.
fn markdown_in(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|err| panic!("{} illisible : {err}", dir.display()))
        .map(|entry| entry.expect("entrée lisible").path())
        .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "md"))
        .collect();
    files.sort();
    files
}

/// Les fichiers texte de `docs/`, sous-dossiers compris.
fn text_files_under(dir: &Path, out: &mut Vec<PathBuf>) {
    const TEXT: [&str; 8] = ["md", "html", "txt", "json", "css", "js", "svg", "csv"];
    for entry in std::fs::read_dir(dir).expect("dossier lisible") {
        let path = entry.expect("entrée lisible").path();
        if path.is_dir() {
            text_files_under(&path, out);
        } else if path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| TEXT.contains(&ext))
        {
            out.push(path);
        }
    }
}

/// Tous les fichiers `.rs` sous `crates/`, concaténés, espaces retirés : la réserve des données
/// d'exemple déjà admises dans le dépôt.
fn example_data_in_code() -> String {
    fn walk(dir: &Path, out: &mut String) {
        for entry in std::fs::read_dir(dir).expect("dossier lisible") {
            let path = entry.expect("entrée lisible").path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                out.push_str(&std::fs::read_to_string(&path).unwrap_or_default());
            }
        }
    }
    let mut out = String::new();
    walk(&repo().join("crates"), &mut out);
    out.retain(|c| !c.is_whitespace());
    out
}

// --- Chemins cités ---------------------------------------------------------------------------

/// Un segment entre accents graves qui désigne un fichier ou un dossier depuis la racine.
fn as_repo_path(token: &str) -> Option<&str> {
    const PREFIXES: [&str; 6] = [
        "crates/",
        "docs/",
        "scripts/",
        "packaging/",
        "site/",
        ".github/",
    ];
    const ROOT: [&str; 15] = [
        "AGENTS.md",
        "README.md",
        "CONTRIBUTING.md",
        "CHANGELOG.md",
        "SECURITY.md",
        "CODE_OF_CONDUCT.md",
        "LICENSE",
        "NOTICE",
        "justfile",
        "flake.nix",
        "flake.lock",
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "deny.toml",
    ];
    let token = token.split(':').next().unwrap_or(token);
    if token.contains([' ', '<', '>', '*', '{', '…', '#']) {
        return None;
    }
    (PREFIXES.iter().any(|p| token.starts_with(p)) || ROOT.contains(&token)).then_some(token)
}

/// Les cibles `](cible)` d'un texte Markdown, sans ancre, hors URL absolue.
fn relative_links(text: &str) -> Vec<&str> {
    text.match_indices("](")
        .filter_map(|(at, _)| {
            let tail = &text[at + 2..];
            let target = &tail[..tail.find(')')?];
            let target = target.split('#').next().unwrap_or(target).trim();
            let absolute = target.contains("://") || target.starts_with("mailto:");
            (!target.is_empty() && !absolute && !target.contains(' ')).then_some(target)
        })
        .collect()
}

fn cited_documents() -> Vec<PathBuf> {
    let mut files = markdown_in(&repo());
    files.extend(markdown_in(&repo().join("docs")));
    files
}

#[test]
fn every_path_cited_by_the_documents_exists() {
    let documents = cited_documents();
    assert!(
        documents.iter().any(|d| d.ends_with("AGENTS.md")),
        "AGENTS.md introuvable : la garde ne lit plus les documents"
    );
    let mut missing = Vec::new();
    for document in &documents {
        let text = read(document);
        for path in text.split('`').skip(1).step_by(2).filter_map(as_repo_path) {
            if !repo().join(path).exists() {
                missing.push(format!(
                    "{} cite `{path}`, absent du dépôt",
                    relative(document)
                ));
            }
        }
        let dir = document.parent().expect("un document a un dossier");
        for target in relative_links(&text) {
            if !dir.join(target).exists() {
                missing.push(format!(
                    "{} : lien ({target}) vers un fichier absent",
                    relative(document)
                ));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

// --- Données réelles -------------------------------------------------------------------------

fn luhn(digits: &str) -> bool {
    let sum: u32 = digits
        .bytes()
        .rev()
        .enumerate()
        .map(|(i, b)| {
            let d = u32::from(b - b'0');
            if i % 2 == 1 {
                let doubled = d * 2;
                if doubled > 9 { doubled - 9 } else { doubled }
            } else {
                d
            }
        })
        .sum();
    sum.is_multiple_of(10)
}

/// Les adresses électroniques d'une ligne, en minuscules.
fn emails(line: &str) -> Vec<(String, String)> {
    let local_char = |c: char| c.is_ascii_alphanumeric() || "._%+-".contains(c);
    let domain_char = |c: char| c.is_ascii_alphanumeric() || ".-".contains(c);
    line.match_indices('@')
        .filter_map(|(at, _)| {
            let mut local: Vec<char> = line[..at]
                .chars()
                .rev()
                .take_while(|&c| local_char(c))
                .collect();
            local.reverse();
            let local: String = local.into_iter().collect();
            let domain: String = line[at + 1..]
                .chars()
                .take_while(|&c| domain_char(c))
                .collect();
            let domain = domain.trim_end_matches(['.', '-']).to_ascii_lowercase();
            let labels: Vec<&str> = domain.split('.').collect();
            let tld = labels.last().copied().unwrap_or_default();
            let named = labels.len() >= 2
                && labels.iter().all(|label| !label.is_empty())
                && tld.len() >= 2
                && tld.chars().all(|c| c.is_ascii_alphabetic());
            (!local.is_empty() && named).then_some((local, domain))
        })
        .collect()
}

fn reserved_domain(domain: &str) -> bool {
    const SUFFIXES: [&str; 4] = [".test", ".example", ".invalid", ".localhost"];
    const EXAMPLE: [&str; 3] = ["example.com", "example.org", "example.net"];
    // Le contact public du mainteneur, cité par la licence et le dépôt.
    const MAINTAINER: &str = "nicolascollier.dev";
    SUFFIXES.iter().any(|s| domain.ends_with(s))
        || EXAMPLE
            .iter()
            .chain(std::iter::once(&MAINTAINER))
            .any(|d| domain == *d || domain.ends_with(&format!(".{d}")))
}

/// Les numéros de téléphone français d'une ligne, ramenés à dix chiffres : `0` suivi d'un
/// chiffre non nul et de quatre paires, ou `+33` suivi d'un chiffre et de quatre paires, avec
/// au plus un séparateur (espace, point, tiret) entre les groupes.
fn french_phones(line: &str) -> Vec<String> {
    let bytes = line.as_bytes();
    let separator = |j: usize| bytes.get(j).is_some_and(|b| b" .-".contains(b));
    let digit = |j: usize| bytes.get(j).is_some_and(u8::is_ascii_digit);
    let mut found = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let boundary = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
        let (mut j, mut number) = if boundary && bytes[i..].starts_with(b"+33") {
            let j = i + 3 + usize::from(separator(i + 3));
            (j, String::from("0"))
        } else if boundary && bytes[i] == b'0' {
            (i + 1, String::from("0"))
        } else {
            i += 1;
            continue;
        };
        if digit(j) && bytes[j] != b'0' {
            number.push(char::from(bytes[j]));
            j += 1;
            for _ in 0..4 {
                let k = j + usize::from(separator(j));
                if digit(k) && digit(k + 1) {
                    number.push(char::from(bytes[k]));
                    number.push(char::from(bytes[k + 1]));
                    j = k + 2;
                } else {
                    break;
                }
            }
        }
        if number.len() == 10 && !bytes.get(j).is_some_and(u8::is_ascii_alphanumeric) {
            found.push(number);
            i = j;
        } else {
            i += 1;
        }
    }
    found
}

fn fiction_phone(number: &str) -> bool {
    const ROOTS: [&str; 6] = ["019900", "026191", "035301", "046571", "053649", "063998"];
    ROOTS.iter().any(|root| number.starts_with(root))
}

/// Les suites de chiffres d'une ligne, groupes séparés par une espace simple réunis
/// (`123 456 789`), avec les lettres collées juste avant (`FR20…`).
fn digit_runs(line: &str) -> Vec<(String, String)> {
    let chars: Vec<char> = line.chars().collect();
    let mut runs = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_ascii_digit() || (i > 0 && chars[i - 1].is_ascii_digit()) {
            i += 1;
            continue;
        }
        let prefix: String = chars[..i]
            .iter()
            .rev()
            .take_while(|c| c.is_ascii_uppercase())
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let mut digits = String::new();
        let mut j = i;
        while j < chars.len() {
            if chars[j].is_ascii_digit() {
                digits.push(chars[j]);
                j += 1;
            } else if chars[j] == ' ' && chars.get(j + 1).is_some_and(char::is_ascii_digit) {
                j += 1;
            } else {
                break;
            }
        }
        let alnum_after = chars.get(j).is_some_and(char::is_ascii_alphanumeric);
        if !alnum_after {
            runs.push((prefix, digits));
        }
        i = j.max(i + 1);
    }
    runs
}

/// SIREN, SIRET ou numéro de TVA français à clé valide dans une suite de chiffres.
fn company_number(prefix: &str, digits: &str) -> Option<String> {
    let siren = match digits.len() {
        9 => digits.to_owned(),
        14 if luhn(digits) => return Some(digits.to_owned()),
        11 if prefix.ends_with("FR") => digits[2..].to_owned(),
        _ => return None,
    };
    luhn(&siren).then_some(siren)
}

/// Les IBAN d'une ligne, espaces retirés.
fn ibans(line: &str) -> Vec<String> {
    line.match_indices(|c: char| c.is_ascii_uppercase())
        .filter_map(|(at, _)| {
            let tail = &line[at..];
            let boundary = at == 0 || !line.as_bytes()[at - 1].is_ascii_alphanumeric();
            let compact: String = tail
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == ' ')
                .filter(|c| *c != ' ')
                .collect();
            let looks = compact.len() >= 15
                && compact.as_bytes()[..2].iter().all(u8::is_ascii_uppercase)
                && compact.as_bytes()[2..4].iter().all(u8::is_ascii_digit)
                && compact[4..]
                    .chars()
                    .all(|c| c.is_ascii_digit() || c.is_ascii_uppercase())
                && compact[4..].chars().filter(char::is_ascii_digit).count() >= 10;
            (boundary && looks).then_some(compact)
        })
        .collect()
}

/// Une suite d'exactement 32 chiffres hexadécimaux : la forme d'un identifiant Notion.
fn has_hex32(line: &str) -> bool {
    line.split(|c: char| !c.is_ascii_alphanumeric())
        .any(|word| word.len() == 32 && word.chars().all(|c| c.is_ascii_hexdigit()))
}

fn has_token(line: &str) -> bool {
    const MARKERS: [&str; 9] = [
        "ntn_",
        "ghp_",
        "gho_",
        "github_pat_",
        "xoxb-",
        "xoxp-",
        "PRIVATE KEY-----",
        "minisign encrypted secret key",
        "notion.so/",
    ];
    let secret = line.match_indices("secret_").any(|(at, _)| {
        line[at + 7..]
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .count()
            >= 20
    });
    let aws = line.match_indices("AKIA").any(|(at, _)| {
        line[at + 4..]
            .chars()
            .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            .count()
            == 16
    });
    secret || aws || MARKERS.iter().any(|m| line.contains(m))
}

fn scanned_files() -> Vec<PathBuf> {
    let mut files = Vec::new();
    text_files_under(&repo().join("docs"), &mut files);
    files.sort();
    files
}

#[test]
fn the_documents_carry_no_real_looking_personal_data_or_secret() {
    let files = scanned_files();
    assert!(
        files.iter().any(|f| f.ends_with("docs/README.md")),
        "docs/README.md introuvable : la garde ne lit plus docs/"
    );
    let examples = example_data_in_code();
    let mut findings = Vec::new();
    for file in &files {
        let name = relative(file);
        for (n, line) in read(file).lines().enumerate() {
            let at = format!("{name}:{}", n + 1);
            for (_, domain) in emails(line) {
                if !reserved_domain(&domain) {
                    findings.push(format!("{at} : adresse hors domaine réservé"));
                }
            }
            for phone in french_phones(line) {
                if !fiction_phone(&phone) {
                    findings.push(format!("{at} : téléphone hors des racines de fiction"));
                }
            }
            for (prefix, digits) in digit_runs(line) {
                if company_number(&prefix, &digits).is_some_and(|n| !examples.contains(&n)) {
                    findings.push(format!(
                        "{at} : SIREN, SIRET ou TVA valide absent des données d'exemple"
                    ));
                }
            }
            for iban in ibans(line) {
                if !examples.contains(&iban) {
                    findings.push(format!("{at} : IBAN absent des données d'exemple"));
                }
            }
            if has_hex32(line) {
                findings.push(format!("{at} : identifiant à 32 chiffres hexadécimaux"));
            }
            if has_token(line) {
                findings.push(format!("{at} : jeton ou clé"));
            }
        }
    }
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn the_detectors_catch_what_they_are_meant_to_catch() {
    // Valeurs fabriquées pour l'occasion, aucune n'est une donnée réelle.
    assert_eq!(
        emails("écrire à a.b@exemple.fr."),
        [("a.b".into(), "exemple.fr".into())]
    );
    assert!(reserved_domain("lumen-conseil.test"));
    assert!(!reserved_domain("exemple.fr"));
    assert_eq!(french_phones("tél. 06 00 00 00 00"), ["0600000000"]);
    assert_eq!(french_phones("+33 1 99 00 12 34"), ["0199001234"]);
    assert!(fiction_phone("0199001234"));
    assert!(!fiction_phone("0600000000"));
    assert!(french_phones("horodatage 1796324597").is_empty());
    assert!(french_phones("0123456789abcdef").is_empty());
    // Assemblé à l'exécution : le numéro n'apparaît pas d'un bloc dans ce fichier, qui fait
    // partie de la réserve des données d'exemple.
    let siren = ["123", "456", "782"];
    let runs = digit_runs(&format!(
        "SIREN {}, TVA FR40{}",
        siren.join(" "),
        siren.concat()
    ));
    assert_eq!(
        company_number(&runs[0].0, &runs[0].1).as_deref(),
        Some(siren.concat().as_str())
    );
    assert_eq!(
        company_number(&runs[1].0, &runs[1].1).as_deref(),
        Some(siren.concat().as_str())
    );
    assert_eq!(company_number("", "123456789"), None);
    let iban = "FR00 0000 0000 0000 0000 0000 000";
    assert_eq!(ibans(&format!("IBAN {iban}")), [iban.replace(' ', "")]);
    assert!(emails("wght@12..96,500").is_empty());
    assert!(has_hex32("page 0123456789abcdef0123456789abcdef"));
    assert!(has_token(&format!("{}_abc", "ntn")));
}
