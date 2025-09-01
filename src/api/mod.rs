use ecdsa::signature::Verifier;
use p256::ecdsa::{SigningKey, VerifyingKey};
use p256::elliptic_curve::sec1::ToEncodedPoint;
use rand::rngs::OsRng;
use base64::{engine::general_purpose::{URL_SAFE_NO_PAD, STANDARD_NO_PAD,URL_SAFE,STANDARD}, Engine};

pub mod get_jwt;
pub mod get_signature;
pub mod get_device_token;
pub mod get_code_challange;
pub mod get_uuid;

#[derive(Debug)]
pub struct jwt{
    signing_key: SigningKey,
    verify_key: VerifyingKey,
    kty: String,
    x_b64: String,
    y_b64: String,
    crv: String,
    d_b64: String,
}

