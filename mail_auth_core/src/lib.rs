//! Pure no-IO mail authentication primitives: DKIM, SPF FSM, and DMARC.

#![cfg_attr(docsrs, feature(doc_cfg))]

mod dkim;
#[cfg(feature = "verify")]
mod dmarc;
mod envelope;
mod error;
#[cfg(feature = "verify")]
mod spf;

#[cfg(feature = "send")]
pub use dkim::DkimSigner;
#[cfg(any(feature = "send", feature = "verify"))]
pub use dkim::ED25519_SIG_LEN;
pub use dkim::{
  DkimAlg, DkimCanon, DkimKey, ED25519_PUB_LEN, ED25519_SEED_LEN, Ed25519KeyPair, RSA_EXP,
  RSA_PQ_LEN, RSA_PRIME_LEN, RsaKeyPair, ed25519_from_seed, rsa_pq_from_bytes, rsa_pq_to_bytes,
};
#[cfg(feature = "verify")]
pub use dkim::{
  DkimPublicKey, DkimSignature, verify_dkim_msg, verify_dkim_raw, verify_dkim_signature,
  verify_dkim_txt,
};
#[cfg(feature = "verify")]
pub use dmarc::{
  DmarcAlignMode, DmarcPolicy, DmarcPolicyAction, DmarcResult, check_domain_align,
  fallback_org_domain,
};
#[cfg(feature = "send")]
pub use envelope::seal_dkim_secret;
pub use envelope::{
  DKIM_AAD_LEN, DKIM_ENVELOPE_OVERHEAD, DKIM_NONCE_LEN, DKIM_TAG_LEN, DkimKeyring, dkim_aad,
  open_dkim_secret, seal_dkim_secret_with_nonce,
};
pub use error::{Error, Result};
#[cfg(feature = "verify")]
pub use spf::{
  SPF_MAX_DNS_LOOKUP, SPF_MAX_VOID_LOOKUP, SpfDnsAnswer, SpfEval, SpfOutcome, SpfQueryKind, SpfStep,
};
