use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE, URL_SAFE_NO_PAD};
use rand::RngCore;
use ring::signature;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::config::auth::AppSettings;
use crate::config::mfa::MfaSettings;
use crate::models::User;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredPasskeyData {
    pub credential_id: String,
    pub public_key: String,
    pub alg: i64,
    pub sign_count: u32,
    #[serde(default)]
    pub aaguid: Option<String>,
    #[serde(default)]
    pub transports: Vec<String>,
    #[serde(default)]
    pub backup_eligible: bool,
    #[serde(default)]
    pub backed_up: bool,
}

#[derive(Debug, Clone)]
pub struct VerifiedRegistration {
    pub credential_id: String,
    pub data: StoredPasskeyData,
}

#[derive(Debug, Clone)]
pub enum PasskeyVerifyError {
    Invalid,
    ChallengeMismatch,
}

pub fn decode_b64url(input: &str) -> Result<Vec<u8>, PasskeyVerifyError> {
    URL_SAFE_NO_PAD
        .decode(input)
        .or_else(|_| URL_SAFE.decode(input))
        .or_else(|_| STANDARD.decode(input))
        .map_err(|_| PasskeyVerifyError::Invalid)
}

pub fn encode_b64url(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

fn random_challenge_b64() -> String {
    let mut bytes = [0_u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    encode_b64url(&bytes)
}

pub fn resolved_rp_id(app_settings: &AppSettings) -> String {
    app_settings.resolved_passkey_rp_id()
}

pub fn resolved_allowed_origins(app_settings: &AppSettings) -> Vec<String> {
    app_settings.resolved_passkey_origins()
}

pub fn generate_registration_options(
    user: &User,
    existing_credential_ids: &[String],
    app_settings: &AppSettings,
    app_name: &str,
) -> Value {
    let rp_id = resolved_rp_id(app_settings);
    let exclude_credentials: Vec<Value> = existing_credential_ids
        .iter()
        .map(|id| json!({ "type": "public-key", "id": id }))
        .collect();

    let user_handle = encode_b64url(user.id.to_string().as_bytes());

    json!({
        "challenge": random_challenge_b64(),
        "rp": {
            "name": app_name,
            "id": rp_id,
        },
        "user": {
            "id": user_handle,
            "name": user.email,
            "displayName": user.name,
        },
        "pubKeyCredParams": [
            { "type": "public-key", "alg": -7 },
            { "type": "public-key", "alg": -257 },
        ],
        "timeout": MfaSettings::PASSKEY_TIMEOUT_MS,
        "excludeCredentials": exclude_credentials,
        "authenticatorSelection": {
            "residentKey": "preferred",
            "userVerification": "preferred",
        },
        "attestation": "none",
    })
}

pub fn generate_authentication_options(allow_credential_ids: &[String], app_settings: &AppSettings) -> Value {
    let rp_id = resolved_rp_id(app_settings);
    let allow: Vec<Value> = allow_credential_ids
        .iter()
        .map(|id| json!({ "type": "public-key", "id": id }))
        .collect();

    json!({
        "challenge": random_challenge_b64(),
        "timeout": MfaSettings::PASSKEY_TIMEOUT_MS,
        "rpId": rp_id,
        "allowCredentials": allow,
        "userVerification": "preferred",
    })
}

pub fn verify_registration(
    options: &Value,
    credential: &Value,
    allowed_origins: &[String],
    rp_id: &str,
) -> Result<VerifiedRegistration, PasskeyVerifyError> {
    let cred_id = credential
        .get("id")
        .or_else(|| credential.get("rawId"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or(PasskeyVerifyError::Invalid)?
        .to_owned();

    let response = credential.get("response").ok_or(PasskeyVerifyError::Invalid)?;
    let client_data_b64 = response
        .get("clientDataJSON")
        .and_then(Value::as_str)
        .ok_or(PasskeyVerifyError::Invalid)?;
    let attestation_b64 = response
        .get("attestationObject")
        .and_then(Value::as_str)
        .ok_or(PasskeyVerifyError::Invalid)?;

    let client_data_bytes = decode_b64url(client_data_b64)?;
    let expected_challenge = options
        .get("challenge")
        .and_then(Value::as_str)
        .ok_or(PasskeyVerifyError::Invalid)?;
    verify_client_data(
        &client_data_bytes,
        "webauthn.create",
        expected_challenge,
        allowed_origins,
    )?;

    let attestation_bytes = decode_b64url(attestation_b64)?;
    let mut cursor = 0;
    let attestation = parse_cbor(&attestation_bytes, &mut cursor)?;
    let auth_data = attestation
        .map_get_str("authData")
        .and_then(CborValue::as_bytes)
        .ok_or(PasskeyVerifyError::Invalid)?;

    let parsed_auth = parse_auth_data(auth_data, rp_id, true)?;
    let (alg, public_key_bytes) = parsed_auth.attested_key.ok_or(PasskeyVerifyError::Invalid)?;

    let transports = response
        .get("transports")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    Ok(VerifiedRegistration {
        credential_id: cred_id.clone(),
        data: StoredPasskeyData {
            credential_id: cred_id,
            public_key: encode_b64url(&public_key_bytes),
            alg,
            sign_count: parsed_auth.sign_count,
            aaguid: parsed_auth.aaguid,
            transports,
            backup_eligible: parsed_auth.backup_eligible,
            backed_up: parsed_auth.backed_up,
        },
    })
}

pub fn verify_authentication(
    options: &Value,
    credential: &Value,
    stored: &StoredPasskeyData,
    allowed_origins: &[String],
    rp_id: &str,
) -> Result<u32, PasskeyVerifyError> {
    let response = credential.get("response").ok_or(PasskeyVerifyError::Invalid)?;
    let client_data_b64 = response
        .get("clientDataJSON")
        .and_then(Value::as_str)
        .ok_or(PasskeyVerifyError::Invalid)?;
    let auth_data_b64 = response
        .get("authenticatorData")
        .and_then(Value::as_str)
        .ok_or(PasskeyVerifyError::Invalid)?;
    let signature_b64 = response
        .get("signature")
        .and_then(Value::as_str)
        .ok_or(PasskeyVerifyError::Invalid)?;

    let client_data_bytes = decode_b64url(client_data_b64)?;
    let expected_challenge = options
        .get("challenge")
        .and_then(Value::as_str)
        .ok_or(PasskeyVerifyError::Invalid)?;
    verify_client_data(&client_data_bytes, "webauthn.get", expected_challenge, allowed_origins)?;

    let auth_data = decode_b64url(auth_data_b64)?;
    let parsed_auth = parse_auth_data(&auth_data, rp_id, false)?;

    // WebAuthn signCount rollback protection when authenticator uses a monotonic counter.
    if (parsed_auth.sign_count != 0 || stored.sign_count != 0) && parsed_auth.sign_count <= stored.sign_count {
        return Err(PasskeyVerifyError::Invalid);
    }

    let sig_bytes = decode_b64url(signature_b64)?;
    let pub_key_bytes = decode_b64url(&stored.public_key)?;

    let client_data_hash = Sha256::digest(&client_data_bytes);
    let mut signed_payload = Vec::with_capacity(auth_data.len() + client_data_hash.len());
    signed_payload.extend_from_slice(&auth_data);
    signed_payload.extend_from_slice(&client_data_hash);

    let alg: &'static dyn signature::VerificationAlgorithm = match stored.alg {
        -7 => &signature::ECDSA_P256_SHA256_ASN1,
        -257 => &signature::RSA_PKCS1_2048_8192_SHA256,
        _ => return Err(PasskeyVerifyError::Invalid),
    };

    signature::UnparsedPublicKey::new(alg, &pub_key_bytes)
        .verify(&signed_payload, &sig_bytes)
        .map_err(|_| PasskeyVerifyError::Invalid)?;

    Ok(parsed_auth.sign_count)
}

fn verify_client_data(
    bytes: &[u8],
    expected_type: &str,
    expected_challenge: &str,
    allowed_origins: &[String],
) -> Result<(), PasskeyVerifyError> {
    #[derive(Deserialize)]
    struct ClientData {
        #[serde(rename = "type")]
        kind: String,
        challenge: String,
        origin: String,
    }

    let data: ClientData = serde_json::from_slice(bytes).map_err(|_| PasskeyVerifyError::Invalid)?;
    if data.kind != expected_type {
        return Err(PasskeyVerifyError::Invalid);
    }
    if data.challenge != expected_challenge {
        return Err(PasskeyVerifyError::ChallengeMismatch);
    }
    if !allowed_origins
        .iter()
        .any(|allowed| origins_match(&data.origin, allowed))
    {
        return Err(PasskeyVerifyError::Invalid);
    }
    Ok(())
}

fn origins_match(actual: &str, expected: &str) -> bool {
    actual.trim_end_matches('/') == expected.trim_end_matches('/')
}

struct ParsedAuthData {
    sign_count: u32,
    aaguid: Option<String>,
    backup_eligible: bool,
    backed_up: bool,
    attested_key: Option<(i64, Vec<u8>)>,
}

fn parse_auth_data(bytes: &[u8], rp_id: &str, require_attested: bool) -> Result<ParsedAuthData, PasskeyVerifyError> {
    if bytes.len() < 37 {
        return Err(PasskeyVerifyError::Invalid);
    }

    let expected_rp_hash = Sha256::digest(rp_id.as_bytes());
    if bytes[..32] != expected_rp_hash[..] {
        return Err(PasskeyVerifyError::Invalid);
    }

    let flags = bytes[32];
    let user_present = (flags & 0x01) != 0;
    let backup_eligible = (flags & 0x08) != 0;
    let backed_up = (flags & 0x10) != 0;
    let has_attested = (flags & 0x40) != 0;

    if !user_present {
        return Err(PasskeyVerifyError::Invalid);
    }

    let sign_count = u32::from_be_bytes([bytes[33], bytes[34], bytes[35], bytes[36]]);

    if !has_attested {
        if require_attested {
            return Err(PasskeyVerifyError::Invalid);
        }
        return Ok(ParsedAuthData {
            sign_count,
            aaguid: None,
            backup_eligible,
            backed_up,
            attested_key: None,
        });
    }

    if bytes.len() < 55 {
        return Err(PasskeyVerifyError::Invalid);
    }

    let aaguid_bytes = &bytes[37..53];
    let aaguid = uuid::Uuid::from_slice(aaguid_bytes)
        .ok()
        .filter(|u| !u.is_nil())
        .map(|u| u.hyphenated().to_string());

    let cred_len = u16::from_be_bytes([bytes[53], bytes[54]]) as usize;
    let key_start = 55 + cred_len;
    if bytes.len() <= key_start {
        return Err(PasskeyVerifyError::Invalid);
    }

    let mut cursor = key_start;
    let cose = parse_cbor(bytes, &mut cursor)?;
    let alg = cose
        .map_get_i64(3)
        .and_then(CborValue::as_i64)
        .ok_or(PasskeyVerifyError::Invalid)?;

    let pub_key = match alg {
        -7 => {
            // COSE EC2 P-256: -2 = x (32B), -3 = y (32B)
            let x = cose
                .map_get_i64(-2)
                .and_then(CborValue::as_bytes)
                .ok_or(PasskeyVerifyError::Invalid)?;
            let y = cose
                .map_get_i64(-3)
                .and_then(CborValue::as_bytes)
                .ok_or(PasskeyVerifyError::Invalid)?;
            if x.len() != 32 || y.len() != 32 {
                return Err(PasskeyVerifyError::Invalid);
            }
            let mut point = Vec::with_capacity(65);
            point.push(0x04);
            point.extend_from_slice(x);
            point.extend_from_slice(y);
            point
        }
        -257 => {
            // COSE RSA RS256: -1 = n, -2 = e -> SubjectPublicKeyInfo / PKCS#1 RSAPublicKey DER
            let n = cose
                .map_get_i64(-1)
                .and_then(CborValue::as_bytes)
                .ok_or(PasskeyVerifyError::Invalid)?;
            let e = cose
                .map_get_i64(-2)
                .and_then(CborValue::as_bytes)
                .ok_or(PasskeyVerifyError::Invalid)?;
            encode_rsa_pkcs1_public_key(n, e)
        }
        _ => return Err(PasskeyVerifyError::Invalid),
    };

    Ok(ParsedAuthData {
        sign_count,
        aaguid,
        backup_eligible,
        backed_up,
        attested_key: Some((alg, pub_key)),
    })
}

fn encode_rsa_pkcs1_public_key(n: &[u8], e: &[u8]) -> Vec<u8> {
    fn der_int(bytes: &[u8]) -> Vec<u8> {
        let mut trimmed = bytes;
        while trimmed.len() > 1 && trimmed[0] == 0 {
            trimmed = &trimmed[1..];
        }
        let mut out = vec![0x02];
        let needs_zero = (trimmed[0] & 0x80) != 0;
        let len = trimmed.len() + usize::from(needs_zero);
        push_der_len(&mut out, len);
        if needs_zero {
            out.push(0);
        }
        out.extend_from_slice(trimmed);
        out
    }

    fn push_der_len(out: &mut Vec<u8>, len: usize) {
        if len < 0x80 {
            out.push(len as u8);
        } else if len <= 0xff {
            out.push(0x81);
            out.push(len as u8);
        } else {
            out.push(0x82);
            out.extend_from_slice(&(len as u16).to_be_bytes());
        }
    }

    let n_der = der_int(n);
    let e_der = der_int(e);
    let mut seq = vec![0x30];
    push_der_len(&mut seq, n_der.len() + e_der.len());
    seq.extend_from_slice(&n_der);
    seq.extend_from_slice(&e_der);
    seq
}

#[derive(Debug)]
enum CborValue {
    Int(i64),
    Bytes(Vec<u8>),
    Text(String),
    #[allow(dead_code)]
    Array(Vec<CborValue>),
    Map(Vec<(CborValue, CborValue)>),
    Other,
}

impl CborValue {
    fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Int(v) => Some(*v),
            _ => None,
        }
    }

    fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            Self::Bytes(b) => Some(b),
            _ => None,
        }
    }

    fn map_get_str(&self, key: &str) -> Option<&CborValue> {
        match self {
            Self::Map(entries) => entries.iter().find_map(|(k, v)| match k {
                Self::Text(s) if s == key => Some(v),
                _ => None,
            }),
            _ => None,
        }
    }

    fn map_get_i64(&self, key: i64) -> Option<&CborValue> {
        match self {
            Self::Map(entries) => entries.iter().find_map(|(k, v)| match k {
                Self::Int(i) if *i == key => Some(v),
                _ => None,
            }),
            _ => None,
        }
    }
}

fn parse_cbor(data: &[u8], pos: &mut usize) -> Result<CborValue, PasskeyVerifyError> {
    if *pos >= data.len() {
        return Err(PasskeyVerifyError::Invalid);
    }
    let initial = data[*pos];
    *pos += 1;
    let major = initial >> 5;
    let add = initial & 0x1f;
    let len = read_cbor_uint(data, pos, add)?;

    match major {
        0 => Ok(CborValue::Int(
            i64::try_from(len).map_err(|_| PasskeyVerifyError::Invalid)?,
        )),
        1 => {
            let signed = -1_i64 - i64::try_from(len).map_err(|_| PasskeyVerifyError::Invalid)?;
            Ok(CborValue::Int(signed))
        }
        2 => {
            let n = usize::try_from(len).map_err(|_| PasskeyVerifyError::Invalid)?;
            let slice = data.get(*pos..*pos + n).ok_or(PasskeyVerifyError::Invalid)?;
            *pos += n;
            Ok(CborValue::Bytes(slice.to_vec()))
        }
        3 => {
            let n = usize::try_from(len).map_err(|_| PasskeyVerifyError::Invalid)?;
            let slice = data.get(*pos..*pos + n).ok_or(PasskeyVerifyError::Invalid)?;
            *pos += n;
            let text = std::str::from_utf8(slice).map_err(|_| PasskeyVerifyError::Invalid)?;
            Ok(CborValue::Text(text.to_owned()))
        }
        4 => {
            let n = usize::try_from(len).map_err(|_| PasskeyVerifyError::Invalid)?;
            let mut items = Vec::with_capacity(n.min(64));
            for _ in 0..n {
                items.push(parse_cbor(data, pos)?);
            }
            Ok(CborValue::Array(items))
        }
        5 => {
            let n = usize::try_from(len).map_err(|_| PasskeyVerifyError::Invalid)?;
            let mut entries = Vec::with_capacity(n.min(64));
            for _ in 0..n {
                let k = parse_cbor(data, pos)?;
                let v = parse_cbor(data, pos)?;
                entries.push((k, v));
            }
            Ok(CborValue::Map(entries))
        }
        6 => parse_cbor(data, pos),
        7 => Ok(CborValue::Other),
        _ => Err(PasskeyVerifyError::Invalid),
    }
}

fn read_cbor_uint(data: &[u8], pos: &mut usize, add: u8) -> Result<u64, PasskeyVerifyError> {
    match add {
        0..=23 => Ok(u64::from(add)),
        24 => {
            let b = *data.get(*pos).ok_or(PasskeyVerifyError::Invalid)?;
            *pos += 1;
            Ok(u64::from(b))
        }
        25 => {
            let slice = data.get(*pos..*pos + 2).ok_or(PasskeyVerifyError::Invalid)?;
            *pos += 2;
            Ok(u64::from(u16::from_be_bytes([slice[0], slice[1]])))
        }
        26 => {
            let slice = data.get(*pos..*pos + 4).ok_or(PasskeyVerifyError::Invalid)?;
            *pos += 4;
            Ok(u64::from(u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]])))
        }
        27 => {
            let slice = data.get(*pos..*pos + 8).ok_or(PasskeyVerifyError::Invalid)?;
            *pos += 8;
            Ok(u64::from_be_bytes([
                slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
            ]))
        }
        _ => Err(PasskeyVerifyError::Invalid),
    }
}
