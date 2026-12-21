// Copyright 2019, 2020 OCI Contributors
// Copyright 2017 Docker, Inc.
// SPDX-License-Identifier: Apache-2.0

use super::*;
use rstest::rstest;

// TestParseDigest: https://github.com/opencontainers/go-digest/blob/v1.0.0/digest_test.go
#[rstest]
#[case::valid_sha256("sha256:e58fcf7418d4390dec8e8fb69d88c06ec07039d651fedd3aa72af9972e7d046b", Ok(()))]
#[case::valid_sha384("sha384:d3fc7881460b7e22e3d172954463dddd7866d17597e7248453c48b3e9d26d9596bf9c4a9cf8072c9d5bad76e19af801d", Ok(()))]
#[case::empty_hex("sha256:", Err(ParseError::DigestInvalidFormat))]
#[case::empty_algorithm_and_hex(":", Err(ParseError::DigestInvalidFormat))]
#[case::just_hex(
    "d41d8cd98f00b204e9800998ecf8427e",
    Err(ParseError::DigestInvalidFormat)
)]
#[case::not_hex_and_too_short(
    "sha256:d41d8cd98f00b204e9800m98ecf8427e",
    Err(ParseError::DigestInvalidLength)
)]
#[case::too_short("sha256:abcdef0123456789", Err(ParseError::DigestInvalidLength))]
#[case::too_short_from_different_algorithm(
    "sha512:abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789",
    Err(ParseError::DigestInvalidLength)
)]
#[case::unknown_algorithm(
    "foo:d41d8cd98f00b204e9800998ecf8427e",
    Err(ParseError::DigestUnsupported)
)]
#[case::repeated_separators("sha384__foo+bar:d3fc7881460b7e22e3d172954463dddd7866d17597e7248453c48b3e9d26d9596bf9c4a9cf8072c9d5bad76e19af801d", Err(ParseError::DigestInvalidFormat))]
#[case::unsupported_algorithm_with_dot("sha384.foo+bar:d3fc7881460b7e22e3d172954463dddd7866d17597e7248453c48b3e9d26d9596bf9c4a9cf8072c9d5bad76e19af801d", Err(ParseError::DigestUnsupported))]
#[case::unsupported_algorithm_with_underscore("sha384_foo+bar:d3fc7881460b7e22e3d172954463dddd7866d17597e7248453c48b3e9d26d9596bf9c4a9cf8072c9d5bad76e19af801d", Err(ParseError::DigestUnsupported))]
#[case::unsupported_base64_algorithm(
    "sha256+b64:LCa0a2j_xo_5m0U8HTBBNBNCLXBkg7-g-YpeiGJm564",
    Err(ParseError::DigestUnsupported)
)]
#[case::uppercase_hex(
    "sha256:E58FCF7418D4390DEC8E8FB69D88C06EC07039D651FEDD3AA72AF9972E7D046B",
    Err(ParseError::DigestInvalidFormat)
)]
fn parse_digest(#[case] input: &str, #[case] expected: Result<(), ParseError>) {
    assert_eq!(validate(input), expected);
}
