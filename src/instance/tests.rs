use super::claim::{decode, encode, file_stem};
use super::{Claim, SingleInstance};
use std::sync::mpsc::channel;
use std::time::Duration;

/// Clé propre au test : les tests tournent en parallèle, et sur la machine d'un développeur.
fn key(name: &str) -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!("karbon-test-{name}-{}-{nanos}", std::process::id())
}

#[test]
fn stems_are_short_safe_and_distinct() {
    let stem = file_stem("com.example/player: data \\ folder");
    assert!(
        stem.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
    );
    assert!(stem.len() <= 32 + 17);
    assert_ne!(file_stem("a-b"), file_stem("a b"));
    assert_eq!(file_stem("same"), file_stem("same"));
}

#[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
#[test]
fn a_second_claim_hands_over_to_the_first() {
    let key = key("handover");
    let (sender, received) = channel();
    let first = match SingleInstance::claim(&key, move |arguments| {
        let _ = sender.send(arguments);
    })
    .expect("first claim")
    {
        Claim::Primary(first) => first,
        Claim::Secondary => panic!("nothing else holds a fresh key"),
    };
    assert!(matches!(
        SingleInstance::claim(&key, |_| {}).expect("second claim"),
        Claim::Secondary
    ));
    let arguments = received
        .recv_timeout(Duration::from_secs(5))
        .expect("the first instance is told");
    // Les arguments du test lui-même (filtre de `cargo test`, etc.).
    assert_eq!(
        arguments,
        std::env::args()
            .skip(1)
            .filter(|a| !a.contains(['\n', '\r']))
            .collect::<Vec<_>>()
    );
    // Libérée (redémarrage) : le lancement suivant redevient la première instance.
    first.release();
    assert!(matches!(
        SingleInstance::claim(&key, |_| {}).expect("claim after release"),
        Claim::Primary(_)
    ));
}

#[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
#[test]
fn different_keys_are_independent() {
    let (a, b) = (key("a"), key("b"));
    let first = SingleInstance::claim(&a, |_| {}).expect("claim a");
    let second = SingleInstance::claim(&b, |_| {}).expect("claim b");
    assert!(matches!(first, Claim::Primary(_)));
    assert!(matches!(second, Claim::Primary(_)));
}

#[test]
fn messages_carry_the_token_and_the_arguments() {
    let arguments = vec![
        "/play".to_string(),
        String::new(),
        "a b".to_string(),
        "x\ny".to_string(),
    ];
    let message = encode("token-1", &arguments);
    let (token, decoded) = decode(message.as_bytes()).expect("well formed");
    assert_eq!(token, "token-1");
    // Un argument sur deux lignes est écarté ; un vide est gardé.
    assert_eq!(decoded, ["/play", "", "a b"]);
    let (token, decoded) = decode(encode("", &[]).as_bytes()).expect("empty");
    assert!(token.is_empty() && decoded.is_empty());
}

#[test]
fn incomplete_or_foreign_messages_are_refused() {
    assert!(decode("activate 2\ntoken\nonly-one\n".as_bytes()).is_none());
    assert!(decode("hello\n".as_bytes()).is_none());
    assert!(decode("".as_bytes()).is_none());
}
