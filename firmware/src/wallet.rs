use ed25519_dalek::{SigningKey, Signer, VerifyingKey};
use sha2::{Sha256, Digest};
use base64::{Engine, engine::general_purpose::STANDARD as B64};

use crate::storage;

pub struct Wallet {
    signing_key: SigningKey,
}

impl Wallet {
    pub fn load_or_create() -> Self {
        match storage::load_key() {
            Some(bytes) => {
                let key: [u8; 32] = bytes.try_into().expect("stored key is fucked");
                Wallet {
                    signing_key: SigningKey::from_bytes(&key),
                }
            }
            None => {
                let key = Self::generate_key();
                storage::save_key(&key);
                Wallet {
                    signing_key: SigningKey::from_bytes(&key),
                }
            }
        }
    }

    fn generate_key() -> [u8; 32] {
        let mut key = [0u8; 32]; // ghetto rng from esp32 hardware
        unsafe {
            for i in 0..32 {
                key[i] = (esp_idf_sys::esp_random() & 0xFF) as u8;
            }
        }
        key
    }

    pub fn get_public_key(&self) -> String {
        let vk = self.signing_key.verifying_key();
        stellar_encode_pubkey(vk.as_bytes())
    }

    pub fn get_short_address(&self) -> String {
        let full = self.get_public_key();
        format!("{}...{}", &full[..4], &full[full.len()-4..])
    }

    pub fn sign(&self, hash_b64: &str, _chain: &str) -> String {
        let hash = B64.decode(hash_b64).unwrap_or_default();
        let sig = self.signing_key.sign(&hash);
        B64.encode(sig.to_bytes())
    }
}

fn stellar_tx_hash(envelope_bytes: &[u8]) -> Vec<u8> {
    let network_id = Sha256::digest(b"Test SDF Network ; September 2015");
    let mut hasher = Sha256::new();
    hasher.update(&network_id);
    hasher.update([0, 0, 0, 2]);
    hasher.update(envelope_bytes);
    hasher.finalize().to_vec()
}

fn stellar_encode_pubkey(raw: &[u8]) -> String {
    // weird ass base32 encoding
    let mut payload = vec![6 << 3];
    payload.extend_from_slice(raw);

    let checksum = crc16(&payload);
    payload.push((checksum & 0xFF) as u8);
    payload.push((checksum >> 8) as u8);

    base32_encode(&payload)
}

fn crc16(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for byte in data {
        crc ^= (*byte as u16) << 8;
        for _ in 0..8 {
            if crc & 0x8000 != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

fn base32_encode(data: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut result = String::new();
    let mut bits = 0u32;
    let mut bit_count = 0;

    for &byte in data {
        bits = (bits << 8) | byte as u32;
        bit_count += 8;
        while bit_count >= 5 {
            bit_count -= 5;
            let idx = ((bits >> bit_count) & 0x1F) as usize;
            result.push(ALPHABET[idx] as char);
        }
    }
    if bit_count > 0 {
        let idx = ((bits << (5 - bit_count)) & 0x1F) as usize;
        result.push(ALPHABET[idx] as char);
    }
    result
}
