use rand::RngExt;
use rand_chacha::ChaCha8Rng;

const FIRST: [&str; 24] = [
    "Ada", "Bruno", "Chiara", "Dawit", "Elif", "Farah", "Goran", "Hana", "Iker", "Jun", "Kofi",
    "Lena", "Mateo", "Nadia", "Omar", "Priya", "Quinn", "Rosa", "Sven", "Tariq", "Uma", "Viktor",
    "Wen", "Yara",
];
const LAST: [&str; 24] = [
    "Abebe",
    "Berg",
    "Costa",
    "Dubois",
    "Eriksen",
    "Fischer",
    "Garcia",
    "Haile",
    "Ito",
    "Jensen",
    "Kovacs",
    "Lindqvist",
    "Mensah",
    "Novak",
    "Okafor",
    "Petrov",
    "Quispe",
    "Ruiz",
    "Sato",
    "Tanaka",
    "Ueda",
    "Varga",
    "Weber",
    "Zhou",
];
/// Reserved names (RFC 2606), so no corpus address can reach anyone.
const DOMAINS: [&str; 4] = ["example.com", "example.org", "example.net", "corpus.test"];

/// Someone who sends and receives corpus mail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub name: String,
    pub address: String,
}

fn pick<'a>(rng: &mut ChaCha8Rng, list: &[&'a str]) -> &'a str {
    list.get(rng.random_range(0..list.len()))
        .copied()
        .unwrap_or_default()
}

/// `count` people with made-up names at reserved domains.
pub fn people(rng: &mut ChaCha8Rng, count: usize) -> Vec<Person> {
    (0..count)
        .map(|n| {
            let (first, last) = (pick(rng, &FIRST), pick(rng, &LAST));
            let domain = pick(rng, &DOMAINS);
            let address = format!(
                "{}.{}{n}@{domain}",
                first.to_lowercase(),
                last.to_lowercase()
            );
            Person {
                name: format!("{first} {last}"),
                address,
            }
        })
        .collect()
}
