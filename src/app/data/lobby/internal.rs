pub const LOBBY_CODES: &[&str] = &[
    // Core game terms
    "Red Queen",
    "Red Agent",
    "Operator",
    "Bureau",
    "Fifth Column",
    "Clearance",
    "Director",
    "Protocol",
    "Contingency",
    "Codeword",
    "Signal",
    "Operation",
    "Manifest",
    "Tribunal",
    "Directive",
    "Breakout",
    "Dossier",
    // Espionage & tradecraft
    "Dead Drop",
    "Sleeper Cell",
    "Double Agent",
    "Safe House",
    "Handler",
    "Mole",
    "Cutout",
    "Cover Story",
    "Cipher",
    "One Time Pad",
    "Numbers Station",
    "Microdot",
    "Wiretap",
    "Burn Notice",
    "Black Bag",
    "False Flag",
    "Counterspy",
    "Defector",
    "Exfiltration",
    "Debrief",
    "Interrogation",
    "Redacted",
    "Confidential",
    "Top Secret",
    "Eyes Only",
    "Classified",
    "Subversion",
    "Propaganda",
    "Tradecraft",
    "Vetting",
    "Polygraph",
    "Surveillance",
    "Diplomatic Pouch",
];

pub fn random_lobby_code() -> String {
    // use rand::seq::SliceRandom;
    // let mut rng = rand::thread_rng();
    // LOBBY_CODES.choose(&mut rng).unwrap().to_string()

    LOBBY_CODES[0].to_string()
}
