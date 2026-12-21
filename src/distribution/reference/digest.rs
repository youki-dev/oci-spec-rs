// Copyright 2019, 2020 OCI Contributors
// Copyright 2017 Docker, Inc.
// SPDX-License-Identifier: Apache-2.0

//! Digest validation from go-digest v1.0.0: [`digest.go`] and [`algorithm.go`].
//! The tests in `digest/tests.rs` port [`TestParseDigest`] from `digest_test.go`.
//!
//! [`digest.go`]: https://github.com/opencontainers/go-digest/blob/v1.0.0/digest.go
//! [`algorithm.go`]: https://github.com/opencontainers/go-digest/blob/v1.0.0/algorithm.go
//! [`TestParseDigest`]: https://github.com/opencontainers/go-digest/blob/v1.0.0/digest_test.go#L22

use super::ParseError;
use regex::Regex;
use std::sync::OnceLock;

const DIGEST_REGEXP_ANCHORED: &str = r"^[a-z0-9]+(?:[.+_-][a-z0-9]+)*:[a-zA-Z0-9=_-]+$";

pub(super) fn validate(digest: &str) -> Result<(), ParseError> {
    let (algorithm, encoded) = digest
        .split_once(':')
        .filter(|(algorithm, encoded)| !algorithm.is_empty() && !encoded.is_empty())
        .ok_or(ParseError::DigestInvalidFormat)?;

    static GENERIC: OnceLock<Regex> = OnceLock::new();
    static SHA256: OnceLock<Regex> = OnceLock::new();
    static SHA384: OnceLock<Regex> = OnceLock::new();
    static SHA512: OnceLock<Regex> = OnceLock::new();
    let (len, encoding) = match algorithm {
        "sha256" => (64, &SHA256),
        "sha384" => (96, &SHA384),
        "sha512" => (128, &SHA512),
        _ => {
            let generic = GENERIC.get_or_init(|| Regex::new(DIGEST_REGEXP_ANCHORED).unwrap());
            return Err(if generic.is_match(digest) {
                ParseError::DigestUnsupported
            } else {
                ParseError::DigestInvalidFormat
            });
        }
    };
    if encoded.len() != len {
        return Err(ParseError::DigestInvalidLength);
    }
    let encoding = encoding.get_or_init(|| Regex::new(&format!(r"^[a-f0-9]{{{len}}}$")).unwrap());
    if !encoding.is_match(encoded) {
        return Err(ParseError::DigestInvalidFormat);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
