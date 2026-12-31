//! Web Push without a middleman: the browser gives an address at its maker's push service, and we
//! send an encrypted message there. RFC 8291 (encryption), RFC 8188 (the body), RFC 8292 (VAPID).

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes128Gcm, Nonce};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use hkdf::Hkdf;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use p256::elliptic_curve::sec1::ToEncodedPoint;
use p256::{PublicKey, SecretKey};
use rand::rngs::OsRng;
use rand::RngCore;
use sha2::Sha256;

/// One record holds the whole message. Push services take at least 4096 bytes.
const RECORD_SIZE: u32 = 4096;
/// What is left for the text after the header, the end mark and the tag
pub const MAX_PLAINTEXT: usize = 3800;

pub fn from_base64url(raw: &str) -> Option<Vec<u8>> {
    URL_SAFE_NO_PAD.decode(raw.trim().trim_end_matches('=')).ok()
}

/// The server's own key. Browsers tie each address to it, so it has to stay the same.
#[derive(Clone)]
pub struct VapidKey(SigningKey);

impl VapidKey {
    pub fn generate() -> Self {
        Self(SigningKey::random(&mut OsRng))
    }

    pub fn parse(raw: &str) -> Option<Self> {
        SigningKey::from_slice(&from_base64url(raw)?).ok().map(Self)
    }

    pub fn private(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.0.to_bytes())
    }

    /// What the browser asks for when it makes an address
    pub fn public(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.0.verifying_key().to_encoded_point(false).as_bytes())
    }

    /// The Authorization header for one push service
    pub fn authorization(&self, audience: &str, contact: &str, expires_at: i64) -> String {
        let header = URL_SAFE_NO_PAD.encode(r#"{"typ":"JWT","alg":"ES256"}"#);
        let claims = serde_json::json!({ "aud": audience, "exp": expires_at, "sub": contact });
        let unsigned = format!("{header}.{}", URL_SAFE_NO_PAD.encode(claims.to_string()));
        let signature: Signature = self.0.sign(unsigned.as_bytes());
        format!(
            "vapid t={unsigned}.{}, k={}",
            URL_SAFE_NO_PAD.encode(signature.to_bytes()),
            self.public()
        )
    }
}

/// Encrypts for one browser. `p256dh` and `auth` are the two keys that it gave with its address.
pub fn encrypt(p256dh: &str, auth: &str, plaintext: &[u8]) -> Option<Vec<u8>> {
    let mut salt = [0u8; 16];
    OsRng.fill_bytes(&mut salt);
    encrypt_with(
        &from_base64url(p256dh)?,
        &from_base64url(auth)?,
        &SecretKey::random(&mut OsRng),
        &salt,
        plaintext,
    )
}

/// Whether the two keys of a browser can be used at all
pub fn valid_keys(p256dh: &str, auth: &str) -> bool {
    from_base64url(p256dh).is_some_and(|k| PublicKey::from_sec1_bytes(&k).is_ok())
        && from_base64url(auth).is_some_and(|a| a.len() == 16)
}

fn encrypt_with(
    their_public: &[u8],
    auth: &[u8],
    our_key: &SecretKey,
    salt: &[u8; 16],
    plaintext: &[u8],
) -> Option<Vec<u8>> {
    if plaintext.len() > MAX_PLAINTEXT {
        return None;
    }
    let theirs = PublicKey::from_sec1_bytes(their_public).ok()?;
    let our_public = our_key.public_key().to_encoded_point(false);
    let shared = p256::ecdh::diffie_hellman(our_key.to_nonzero_scalar(), theirs.as_affine());

    let mut info = b"WebPush: info\0".to_vec();
    info.extend_from_slice(their_public);
    info.extend_from_slice(our_public.as_bytes());
    let mut secret = [0u8; 32];
    Hkdf::<Sha256>::new(Some(auth), shared.raw_secret_bytes())
        .expand(&info, &mut secret)
        .ok()?;

    let keys = Hkdf::<Sha256>::new(Some(salt), &secret);
    let (mut key, mut nonce) = ([0u8; 16], [0u8; 12]);
    keys.expand(b"Content-Encoding: aes128gcm\0", &mut key).ok()?;
    keys.expand(b"Content-Encoding: nonce\0", &mut nonce).ok()?;

    let mut record = plaintext.to_vec();
    record.push(2); // marks the last record
    let sealed = Aes128Gcm::new_from_slice(&key)
        .ok()?
        .encrypt(Nonce::from_slice(&nonce), record.as_slice())
        .ok()?;

    let mut body = salt.to_vec();
    body.extend_from_slice(&RECORD_SIZE.to_be_bytes());
    body.push(our_public.len() as u8);
    body.extend_from_slice(our_public.as_bytes());
    body.extend_from_slice(&sealed);
    Some(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::ecdsa::signature::Verifier;

    /// The worked example in RFC 8291, section 5
    #[test]
    fn encrypts_like_the_standard() {
        let our_key = SecretKey::from_slice(
            &from_base64url("yfWPiYE-n46HLnH0KqZOF1fJJU3MYrct3AELtAQ-oRw").unwrap(),
        )
        .unwrap();
        let salt: [u8; 16] = from_base64url("DGv6ra1nlYgDCS1FRnbzlw").unwrap().try_into().unwrap();
        let body = encrypt_with(
            &from_base64url("BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4").unwrap(),
            &from_base64url("BTBZMqHH6r4Tts7J_aSIgg").unwrap(),
            &our_key,
            &salt,
            b"When I grow up, I want to be a watermelon",
        )
        .unwrap();
        assert_eq!(
            URL_SAFE_NO_PAD.encode(body),
            "DGv6ra1nlYgDCS1FRnbzlwAAEABBBP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A_yl95bQpu6cVPTpK4Mqgkf1CXztLVBSt2Ks3oZwbuwXPXLWyouBWLVWGNWQexSgSxsj_Qulcy4a-fN"
        );
    }

    #[test]
    fn signs_with_a_key_that_survives_a_restart() {
        let key = VapidKey::generate();
        let again = VapidKey::parse(&key.private()).unwrap();
        assert_eq!(key.public(), again.public());

        let header = again.authorization("https://push.example", "https://bf.example", 1_800_000_000);
        let token = header.strip_prefix("vapid t=").unwrap().split(',').next().unwrap();
        let (unsigned, signature) = token.rsplit_once('.').unwrap();
        let signature = Signature::from_slice(&from_base64url(signature).unwrap()).unwrap();
        key.0.verifying_key().verify(unsigned.as_bytes(), &signature).unwrap();
    }

    #[test]
    fn refuses_keys_that_are_not_keys() {
        assert!(!valid_keys("abc", "BTBZMqHH6r4Tts7J_aSIgg"));
        assert!(encrypt("abc", "BTBZMqHH6r4Tts7J_aSIgg", b"x").is_none());
    }
}
