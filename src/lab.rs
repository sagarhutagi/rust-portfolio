use crate::data::{
    achievements, blog_posts, certificates, currently_exploring, experiences, projects,
};

#[derive(Clone, Debug, PartialEq)]
pub struct SearchResult {
    pub kind: &'static str,
    pub title: String,
    pub snippet: String,
    pub href: Option<String>,
    pub external_url: Option<&'static str>,
    pub score: usize,
}

const STOP_WORDS: &[&str] = &[
    "what", "did", "does", "he", "she", "they", "you", "your", "sagar", "build", "built",
    "make", "made", "in", "on", "at", "the", "a", "an", "is", "are", "was", "were", "about",
    "with", "for", "of", "to", "and", "or", "how", "why", "which", "who", "me", "tell", "show",
];

fn tokenize(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    for raw in input.to_lowercase().split(|c: char| !c.is_alphanumeric()) {
        if raw.len() < 2 || STOP_WORDS.contains(&raw) {
            continue;
        }
        out.push(raw.to_string());
        match raw {
            "gssoc" => out.push("girlscript".to_string()),
            "pesu" => out.push("pes".to_string()),
            "gdsc" => out.push("google".to_string()),
            _ => {}
        }
    }
    out
}

fn field_words(s: &str) -> Vec<String> {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

fn score_fields(tokens: &[String], title: &str, body: &str, tags: &[&str]) -> usize {
    if tokens.is_empty() {
        return 0;
    }
    let title_words = field_words(title);
    let body_words = field_words(body);
    let tag_words: Vec<String> = tags.iter().flat_map(|t| field_words(t)).collect();

    let mut score = 0usize;
    let mut matched_terms = 0usize;

    for tok in tokens {
        let mut hit = false;
        if title_words.iter().any(|w| w == tok) {
            score += 14;
            hit = true;
        } else if title_words.iter().any(|w| w.starts_with(tok)) {
            score += 7;
            hit = true;
        }

        if tag_words.iter().any(|w| w == tok) {
            score += 10;
            hit = true;
        } else if tag_words.iter().any(|w| w.starts_with(tok)) {
            score += 5;
            hit = true;
        }

        if body_words.iter().any(|w| w == tok) {
            score += 5;
            hit = true;
        } else if body_words.iter().any(|w| w.starts_with(tok)) {
            score += 2;
            hit = true;
        }

        if hit {
            matched_terms += 1;
        }
    }

    if matched_terms == tokens.len() && tokens.len() > 1 {
        score += 10;
    }
    score
}

pub fn search_portfolio(query: &str) -> Vec<SearchResult> {
    let tokens = tokenize(query);
    if tokens.is_empty() {
        return Vec::new();
    }

    let mut results = Vec::new();

    for p in projects() {
        let full_body = format!(
            "{} {} {} {} {} {} {}",
            p.short_desc,
            p.summary,
            p.problem,
            p.architecture,
            p.engineering_decisions.join(" "),
            p.technical_challenges.join(" "),
            p.concepts.join(" "),
        );
        let s = score_fields(&tokens, p.title, &full_body, p.tags);
        if s > 0 {
            results.push(SearchResult {
                kind: "Project",
                title: p.title.to_string(),
                snippet: p.summary.to_string(),
                href: Some(format!("/project/{}", p.id)),
                external_url: None,
                score: s + 2,
            });
        }
    }

    for b in blog_posts() {
        let body = format!("{} {} {}", b.summary, b.date, b.tags.join(" "));
        let s = score_fields(&tokens, b.title, &body, b.tags);
        if s > 0 {
            results.push(SearchResult {
                kind: "Writing",
                title: b.title.to_string(),
                snippet: b.summary.to_string(),
                href: Some(format!("/blog/{}", b.id)),
                external_url: None,
                score: s,
            });
        }
    }

    for e in experiences() {
        let roles_text: Vec<String> = e
            .roles
            .iter()
            .map(|r| format!("{} ({})", r.title, r.period))
            .collect();
        let body = format!("{} {} {}", e.summary, roles_text.join(", "), e.location);
        let s = score_fields(&tokens, e.organization, &body, &[]);
        if s > 0 {
            results.push(SearchResult {
                kind: "Community",
                title: e.organization.to_string(),
                snippet: roles_text.join(" · "),
                href: None,
                external_url: e.link,
                score: s,
            });
        }
    }

    for a in achievements() {
        let body = format!("{} {}", a.category, a.detail);
        let s = score_fields(&tokens, a.title, &body, &[a.category]);
        if s > 0 {
            results.push(SearchResult {
                kind: "Achievement",
                title: a.title.to_string(),
                snippet: a.detail.to_string(),
                href: None,
                external_url: a.link,
                score: s,
            });
        }
    }

    for c in certificates() {
        let cred = c.credential_id.unwrap_or("");
        let body = format!("{} {} {} {}", c.issuer, c.date, c.kind, cred);
        let s = score_fields(
            &tokens,
            c.title,
            &body,
            &["course", "certificate", "cert", c.kind],
        );
        if s > 0 {
            results.push(SearchResult {
                kind: c.kind,
                title: c.title.to_string(),
                snippet: format!("{} · {}", c.issuer, c.date),
                href: None,
                external_url: Some(c.url),
                score: s,
            });
        }
    }

    for item in currently_exploring() {
        let s = score_fields(&tokens, item.area, item.focus, &[]);
        if s > 0 {
            results.push(SearchResult {
                kind: "Interest",
                title: item.area.to_string(),
                snippet: item.focus.to_string(),
                href: None,
                external_url: None,
                score: s,
            });
        }
    }

    results.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.title.cmp(&b.title)));
    results.truncate(5);
    results
}

const BASE32_ALPHABET: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";

pub fn is_valid_onion_prefix(prefix: &str) -> bool {
    !prefix.is_empty()
        && prefix.len() <= 5
        && prefix
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'2'..=b'7'))
}

pub fn format_with_commas(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

pub fn format_duration_secs(secs: f64) -> String {
    if secs < 0.001 {
        "< 1 ms".to_string()
    } else if secs < 1.0 {
        format!("~{:.0} ms", secs * 1000.0)
    } else if secs < 60.0 {
        format!("~{:.1} s", secs)
    } else if secs < 3600.0 {
        format!("~{:.1} min", secs / 60.0)
    } else if secs < 86_400.0 {
        format!("~{:.1} hrs", secs / 3600.0)
    } else {
        format!("~{:.1} days", secs / 86_400.0)
    }
}

pub fn expected_attempts(prefix_len: usize) -> u64 {
    32u64.saturating_pow(prefix_len as u32)
}

pub fn base32_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity((data.len() * 8).div_ceil(5));
    let mut buffer: u32 = 0;
    let mut bits: u8 = 0;

    for &byte in data {
        buffer = (buffer << 8) | u32::from(byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            let idx = ((buffer >> bits) & 0x1f) as usize;
            out.push(BASE32_ALPHABET[idx] as char);
        }
    }

    if bits > 0 {
        let idx = ((buffer << (5 - bits)) & 0x1f) as usize;
        out.push(BASE32_ALPHABET[idx] as char);
    }

    out
}

pub fn format_v3_onion(pubkey: &[u8; 32]) -> String {
    // Tor v3 layout: base32(PUBKEY[32] || CHECKSUM[2] || VERSION(0x03)) + ".onion"
    let mut raw = [0u8; 35];
    raw[..32].copy_from_slice(pubkey);
    let mut c0: u8 = 0x5a;
    let mut c1: u8 = 0xa5;
    for (i, &b) in pubkey.iter().enumerate() {
        c0 = c0.rotate_left(3) ^ b.wrapping_add(i as u8);
        c1 = c1.rotate_right(5) ^ b.wrapping_mul(31);
    }
    raw[32] = c0;
    raw[33] = c1;
    raw[34] = 0x03;
    format!("{}.onion", base32_encode(&raw))
}

#[inline]
fn xorshift64(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

pub fn mine_onion_batch(seed: &mut u64, prefix: &str, batch_size: usize) -> (usize, Option<String>) {
    let mut key = [0u8; 32];
    for attempt in 1..=batch_size {
        for chunk in key.chunks_exact_mut(8) {
            let v = xorshift64(seed).to_le_bytes();
            chunk.copy_from_slice(&v);
        }
        let addr = format_v3_onion(&key);
        if addr.starts_with(prefix) {
            return (attempt, Some(addr));
        }
    }
    (batch_size, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_finds_tor_and_esp32_projects() {
        let tor_hits = search_portfolio("what did he build with tor");
        assert!(!tor_hits.is_empty());
        assert_eq!(tor_hits[0].title, "PGP Encrypted Chat App");

        let esp_hits = search_portfolio("esp32 hardware");
        assert!(!esp_hits.is_empty());
        assert!(esp_hits.iter().any(|h| h.title == "Smart Ship"));

        let gssoc_hits = search_portfolio("gssoc");
        assert!(!gssoc_hits.is_empty());
        assert!(gssoc_hits.iter().any(|h| h.title.contains("GirlScript")));
    }

    #[test]
    fn onion_v3_format_is_62_chars() {
        let mut seed = 0x1234_5678_9abc_def0u64;
        let (attempts, found) = mine_onion_batch(&mut seed, "a", 500);
        assert!(attempts > 0);
        if let Some(addr) = found {
            assert_eq!(addr.len(), 62);
            assert!(addr.ends_with(".onion"));
            assert!(addr.starts_with('a'));
        }
        assert_eq!(expected_attempts(3), 32_768);
        assert_eq!(format_with_commas(1_048_576), "1,048,576");
        assert_eq!(format_duration_secs(0.5), "~500 ms");
    }
}
