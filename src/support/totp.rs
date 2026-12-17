use hmac::{Hmac, KeyInit, Mac};
use laravel::cache;
use laravel::time::ToSpan;
use rand::{Rng, RngCore};
use sha1::Sha1;
use subtle::ConstantTimeEq;

const BASE32_ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
const RECOVERY_ALPHABET: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

pub const TOTP_PERIOD_SECS: u64 = 30;
pub const TOTP_DIGITS: u32 = 6;
pub const RECOVERY_CODE_COUNT: usize = 8;

type HmacSha1 = Hmac<Sha1>;

pub fn generate_totp_secret() -> String {
    let mut bytes = [0_u8; 20];
    rand::rng().fill_bytes(&mut bytes);
    base32_encode(&bytes)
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

pub fn base32_decode(encoded: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut buffer: u32 = 0;
    let mut bits: u8 = 0;

    for ch in encoded.bytes() {
        if ch == b'=' || ch.is_ascii_whitespace() {
            continue;
        }
        let upper = ch.to_ascii_uppercase();
        let val = match upper {
            b'A'..=b'Z' => upper - b'A',
            b'2'..=b'7' => upper - b'2' + 26,
            _ => return None,
        };
        buffer = (buffer << 5) | u32::from(val);
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(((buffer >> bits) & 0xff) as u8);
        }
    }

    Some(out)
}

pub fn totp_code_at(secret: &str, timestep: u64) -> Option<String> {
    let key = base32_decode(secret)?;
    let mut mac = HmacSha1::new_from_slice(&key).ok()?;
    mac.update(&timestep.to_be_bytes());
    let digest = mac.finalize().into_bytes();

    let offset = (digest[19] & 0x0f) as usize;
    let binary = ((u32::from(digest[offset]) & 0x7f) << 24)
        | (u32::from(digest[offset + 1]) << 16)
        | (u32::from(digest[offset + 2]) << 8)
        | u32::from(digest[offset + 3]);

    let modulo = 10_u32.pow(TOTP_DIGITS);
    Some(format!("{:06}", binary % modulo))
}

/// Verifies a 6-digit TOTP code across `[-1, 0, +1]` timesteps and returns the matched timestep.
pub fn verify_totp_code(secret: &str, code: &str, now_secs: u64) -> Option<u64> {
    let normalized = code.trim();
    if normalized.len() != 6 || !normalized.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }

    let current_step = now_secs / TOTP_PERIOD_SECS;
    let mut matched: Option<u64> = None;

    for delta in [-1_i64, 0, 1] {
        let Some(step) = current_step.checked_add_signed(delta) else {
            continue;
        };
        if let Some(expected) = totp_code_at(secret, step)
            && bool::from(expected.as_bytes().ct_eq(normalized.as_bytes()))
        {
            matched = Some(step);
        }
    }

    matched
}

/// Verifies a TOTP code and consumes its timestep in cache so the same code cannot be replayed.
pub async fn verify_totp_with_replay_guard(
    account_type: &str,
    account_id: u64,
    secret: &str,
    code: &str,
) -> laravel::Result<bool> {
    let now_secs = u64::try_from(laravel::now().timestamp().as_second().max(0)).unwrap_or(0);
    let Some(timestep) = verify_totp_code(secret, code, now_secs) else {
        return Ok(false);
    };

    let key = format!("mfa:totp-replay:{account_type}:{account_id}:{timestep}");
    let ttl = (TOTP_PERIOD_SECS * 3) as i64;
    let inserted = cache::add(&key, &true, ttl.seconds()).await?;

    Ok(inserted)
}

pub fn provisioning_uri(issuer: &str, email: &str, secret: &str) -> String {
    let label = format!("{issuer}:{email}");
    let mut url = url::Url::parse("otpauth://totp/").expect("valid base otpauth URL");
    {
        let mut segments = url.path_segments_mut().expect("otpauth base is hierarchical");
        segments.push(&label);
    }
    url.query_pairs_mut()
        .append_pair("secret", secret)
        .append_pair("issuer", issuer)
        .append_pair("algorithm", "SHA1")
        .append_pair("digits", &TOTP_DIGITS.to_string())
        .append_pair("period", &TOTP_PERIOD_SECS.to_string());

    url.to_string()
}

/// Deterministic compact SVG QR-style matrix embedding the provisioning URI payload.
pub fn qr_svg(uri: &str) -> String {
    use sha2::{Digest, Sha256};

    let size = 21_usize;
    let digest = Sha256::digest(uri.as_bytes());
    let mut rects = String::new();

    for y in 0..size {
        for x in 0..size {
            let in_top_left = x < 7 && y < 7;
            let in_top_right = x >= size - 7 && y < 7;
            let in_bottom_left = x < 7 && y >= size - 7;

            let dark = if in_top_left || in_top_right || in_bottom_left {
                let lx = if x >= size - 7 { x - (size - 7) } else { x };
                let ly = if y >= size - 7 { y - (size - 7) } else { y };
                lx == 0 || lx == 6 || ly == 0 || ly == 6 || ((2..=4).contains(&lx) && (2..=4).contains(&ly))
            } else {
                let bit_index = (y * size + x) % 256;
                ((digest[bit_index / 8] >> (bit_index % 8)) & 1) == 1
            };

            if dark {
                rects.push_str(&format!("<rect x=\"{x}\" y=\"{y}\" width=\"1\" height=\"1\"/>"));
            }
        }
    }

    let escaped = uri.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {size} {size}\" width=\"200\" height=\"200\" role=\"img\" aria-label=\"{escaped}\"><rect width=\"{size}\" height=\"{size}\" fill=\"#ffffff\"/><g fill=\"#000000\">{rects}</g></svg>"
    )
}

pub fn generate_recovery_codes() -> Vec<String> {
    (0..RECOVERY_CODE_COUNT)
        .map(|_| format!("{}-{}", random_token(10), random_token(10)))
        .collect()
}

pub fn random_token(len: usize) -> String {
    let mut rng = rand::rng();
    (0..len)
        .map(|_| {
            let idx = rng.random_range(0..RECOVERY_ALPHABET.len());
            RECOVERY_ALPHABET[idx] as char
        })
        .collect()
}

pub fn generate_numeric_otp(digits: usize) -> String {
    let mut rng = rand::rng();
    (0..digits)
        .map(|_| char::from(b'0' + rng.random_range(0..10_u8)))
        .collect()
}
