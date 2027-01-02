use aes::Aes256;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use aes::cipher::{BlockModeDecrypt, BlockModeEncrypt, KeyIvInit, block_padding::Pkcs7};
use sha2::{Digest, Sha256};

type Aes256CbcEnc = cbc::Encryptor<Aes256>;
type Aes256CbcDec = cbc::Decryptor<Aes256>;

const ITERATIONS: u32 = 100_000;
const KEY_SIZE: usize = 32;
const SALT_SIZE: usize = 16;

fn derive_key(password: &str, salt: &[u8]) -> [u8; KEY_SIZE] {
    let mut key = [0u8; KEY_SIZE];
    pbkdf2::pbkdf2_hmac::<Sha256>(password.as_bytes(), salt, ITERATIONS, &mut key);
    key
}

fn random_bytes(n: usize) -> Vec<u8> {
    use windows::Win32::Security::Cryptography::{BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG};
    let mut out = vec![0u8; n];
    if n > 0 {
        let status = unsafe {
            BCryptGenRandom(None, &mut out, BCRYPT_USE_SYSTEM_PREFERRED_RNG)
        };
        if status.0 != 0 {
            // Repli improbable (BCrypt indisponible) : jamais de secret en clair,
            // on garde un mélange dépendant du temps/pid plutôt que des zéros.
            let mut seed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0x9E3779B97F4A7C15)
                ^ ((std::process::id() as u64) << 32)
                ^ 0xA0761D6478BD642F;
            for b in out.iter_mut() {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                *b = seed as u8;
            }
        }
    }
    out
}

/// Comparaison à temps constant (pas de sortie anticipée sur le premier octet différent).
/// Empreinte stable (SHA-256 hex) d'un chemin, insensible a la casse, pour
/// masquer les raccourcis d'un Private Box verrouille sans stocker le chemin.
pub fn hash_path(path: &str) -> String {
    let mut h = Sha256::new();
    h.update(path.trim().to_lowercase().as_bytes());
    h.finalize()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect::<String>()
}

pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for i in 0..a.len() {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}

pub fn hash_password(password: &str) -> String {
    let salt = random_bytes(SALT_SIZE);
    let hash = derive_key(password, &salt);
    let mut result = Vec::with_capacity(SALT_SIZE + KEY_SIZE);
    result.extend_from_slice(&salt);
    result.extend_from_slice(&hash);
    STANDARD.encode(result)
}

pub fn verify_password(password: &str, stored_b64: &str) -> bool {
    let Ok(stored) = STANDARD.decode(stored_b64.trim()) else { return false };
    if stored.len() != SALT_SIZE + KEY_SIZE {
        return false;
    }
    let (salt, expected) = stored.split_at(SALT_SIZE);
    let actual = derive_key(password, salt);
    constant_time_eq(&actual, expected)
}

pub fn encrypt_string(plaintext: &str, password: &str) -> String {
    let mut iv = [0u8; 16];
    iv.copy_from_slice(&random_bytes(16));
    let key = derive_key(password, &iv);
    let cipher = Aes256CbcEnc::new(&key.into(), &iv.into());
    let ct = cipher.encrypt_padded_vec::<Pkcs7>(plaintext.as_bytes());
    let mut result = Vec::with_capacity(16 + ct.len());
    result.extend_from_slice(&iv);
    result.extend_from_slice(&ct);
    STANDARD.encode(result)
}

pub fn decrypt_string(cipher_b64: &str, password: &str) -> Option<String> {
    let data = STANDARD.decode(cipher_b64.trim()).ok()?;
    if data.len() <= 16 {
        return None;
    }
    let (iv, ct) = data.split_at(16);
    let key = derive_key(password, iv);
    let mut iv_arr = [0u8; 16];
    iv_arr.copy_from_slice(iv);
    let cipher = Aes256CbcDec::new(&key.into(), &iv_arr.into());
    let pt = cipher.decrypt_padded_vec::<Pkcs7>(ct).ok()?;
    String::from_utf8(pt).ok()
}