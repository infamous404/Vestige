//! The bundled databases must stay byte-for-byte what DB-IP published.

use sha2::{Digest, Sha256};

#[test]
fn files_match_their_pinned_sha256() {
    assert_eq!(
        hex::encode(Sha256::digest(vestige_dbip_data::COUNTRY_MMDB)),
        vestige_dbip_data::COUNTRY_SHA256
    );
    assert_eq!(
        hex::encode(Sha256::digest(vestige_dbip_data::ASN_MMDB)),
        vestige_dbip_data::ASN_SHA256
    );
}
