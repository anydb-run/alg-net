use std::result;

use thiserror::Error;

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum Error {
  #[error("invalid RSA prime")]
  InvalidRsaPrime,
  #[error("invalid key size")]
  InvalidKeySize,
  #[error("invalid RSA key")]
  InvalidRsaKey,
  #[error("invalid public key")]
  InvalidPublicKey,
  #[error("invalid Ed25519 key")]
  InvalidEd25519Key,
  #[error("invalid base64 encoding")]
  InvalidBase64,
  #[error("invalid signature")]
  InvalidSignature,
  #[error("invalid DKIM tag")]
  InvalidDkimTag,
  #[error("unsupported DKIM algorithm")]
  UnsupportedAlg,
  #[error("unsupported DKIM canonicalization")]
  UnsupportedCanon,
  #[error("body hash mismatch")]
  BodyHashMismatch,
  #[error("signature mismatch")]
  SignatureMismatch,
  #[error("missing required header")]
  HeaderMissing,
  #[error("random generator failure")]
  Rng,
  #[error("invalid SPF record")]
  SpfSyntax,
  #[error("invalid DMARC syntax")]
  DmarcSyntax,
  #[error("duplicate DMARC tag")]
  DmarcDuplicateTag,
  #[error("missing required DMARC tag")]
  DmarcMissingTag,
  #[error("invalid DMARC version")]
  DmarcInvalidVersion,
  #[error("invalid DMARC tag value")]
  DmarcInvalidValue,
  #[error("cryptographic envelope error: {0}")]
  Crypto(&'static str),
}

pub type Result<T> = result::Result<T, Error>;
