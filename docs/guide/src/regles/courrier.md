# Courrier

Le courrier relève les lettres d’un compte, les range près de leur dossier et prépare les réponses. Le cœur décide du texte, de la retenue et du rattachement ; la crate qui parle au serveur (`griffe-mail`) reste à part.

### R-COU-01 — Les images distantes d’une lettre reçue restent bloquées tant qu’on ne les demande pas

- **Énoncé** : les images `http` et `https` d’une lettre reçue ne sont pas chargées par défaut. Le réglage les autorise, et peut les bloquer de nouveau. Une adresse d’image encodée reste une adresse distante.
- **Conditions et exceptions** : les images jointes au message, et les images `data:`, ne passent pas par ce réglage.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/mail/commands.rs` `SetRemoteImages` ; `crates/griffe-core/src/mail/received.rs` `received_fragment`, `sanitize`
- **Tests** : `crates/griffe-core/src/mail/mod.rs` `remote_images_stay_out_until_they_are_asked` ; `crates/griffe-core/src/mail/received.rs` `remote_images_stay_only_when_they_are_allowed`, `an_encoded_image_address_is_still_remote`, `a_data_image_stays_when_remote_content_is_blocked`
- **Limite connue** : aucune.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-COU-02 — La relève copie au plus seize adresses tenues

- **Énoncé** : la relève ne copie que les lettres où figure une adresse tenue, dans les en-têtes d’envoi et de destination. La liste compte au plus seize adresses ; au-delà, la commande refuse. Une liste vide, sans l’option « tout le compte », n’ouvre pas la relève.
- **Conditions et exceptions** : les adresses sont normalisées en minuscules et dédoublonnées. `Reply-To` et `Sender` ne font pas entrer une lettre. L’option « tout le compte » lit la boîte de réception et les envoyés, et ignore la liste. Un agent ne change pas la liste sans confirmation humaine.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/mail/inbound.rs` `KEPT_ADDRESS_CAP` ; `crates/griffe-core/src/mail/commands.rs` `SetKeptAddresses`
- **Tests** : `crates/griffe-core/src/mail/releve.rs` `seventeen_addresses_are_refused_and_an_empty_list_is_kept`, `a_kept_list_drops_the_other_address_and_the_cursor_still_advances`, `choosing_addresses_sweeps_the_letter_that_is_outside`
- **Limite connue** : aucune.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-COU-03 — Une réponse reçue retient la prochaine relance du dossier, sans entrer au journal

- **Énoncé** : quand la relève trouve une réponse rattachée à un dossier, elle retient la prochaine relance automatique de ce dossier, une seule fois. Le corps de la lettre reste dans le miroir du courrier ; il n’entre pas au journal d’audit.
- **Conditions et exceptions** : une seconde relève des mêmes lettres ne retient rien de plus. La retenue se lève par `ReleaseReplyHold`.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/mail/releve.rs` `absorb` ; `crates/griffe-core/src/mail/commands.rs` `HoldReply`, `ReleaseReplyHold`
- **Tests** : `crates/griffe-core/src/mail/releve.rs` `a_reply_is_held_once_and_its_body_stays_out_of_the_audit`
- **Limite connue** : aucune.
- **Relu** : 3 décembre 2026, sur `f946fa80`.
