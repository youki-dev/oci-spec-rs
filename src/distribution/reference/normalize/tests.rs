use super::super::{ParseError, Reference};
use rstest::rstest;

// The validation tables share six inputs. TestValidateRemoteName omits those
// rows because TestValidateReferenceName already checks them.

// TestValidateReferenceName: https://github.com/distribution/reference/blob/v0.6.0/normalize_test.go
#[rstest]
#[case::docker_hub_namespace("docker/docker", Ok(("docker.io", "docker/docker", "latest")))]
#[case::explicit_library_namespace("library/debian", Ok(("docker.io", "library/debian", "latest")))]
#[case::implicit_library_namespace("debian", Ok(("docker.io", "library/debian", "latest")))]
#[case::localhost_with_library_path("localhost/library/debian", Ok(("localhost", "library/debian", "latest")))]
#[case::localhost_with_single_component("localhost/debian", Ok(("localhost", "debian", "latest")))]
#[case::uppercase_host_with_library_path("LOCALDOMAIN/library/debian", Ok(("LOCALDOMAIN", "library/debian", "latest")))]
#[case::uppercase_host_with_single_component("LOCALDOMAIN/debian", Ok(("LOCALDOMAIN", "debian", "latest")))]
#[case::explicit_docker_hub_namespace("docker.io/docker/docker", Ok(("docker.io", "docker/docker", "latest")))]
#[case::explicit_docker_hub_library_path("docker.io/library/debian", Ok(("docker.io", "library/debian", "latest")))]
#[case::explicit_docker_hub_single_component("docker.io/debian", Ok(("docker.io", "library/debian", "latest")))]
#[case::legacy_docker_hub_namespace("index.docker.io/docker/docker", Ok(("docker.io", "docker/docker", "latest")))]
#[case::legacy_docker_hub_library_path("index.docker.io/library/debian", Ok(("docker.io", "library/debian", "latest")))]
#[case::legacy_docker_hub_single_component("index.docker.io/debian", Ok(("docker.io", "library/debian", "latest")))]
#[case::ipv4_with_port_and_namespace("127.0.0.1:5000/docker/docker", Ok(("127.0.0.1:5000", "docker/docker", "latest")))]
#[case::ipv4_with_port_and_library_path("127.0.0.1:5000/library/debian", Ok(("127.0.0.1:5000", "library/debian", "latest")))]
#[case::ipv4_with_port_and_single_component("127.0.0.1:5000/debian", Ok(("127.0.0.1:5000", "debian", "latest")))]
#[case::bare_ipv4_as_repository("192.168.0.1", Ok(("docker.io", "library/192.168.0.1", "latest")))]
#[case::port_like_tag_after_ipv4("192.168.0.1:80", Ok(("docker.io", "library/192.168.0.1", "80")))]
#[case::ipv4_with_single_digit_port("192.168.0.1:8/debian", Ok(("192.168.0.1:8", "debian", "latest")))]
#[case::ipv4_with_five_digit_port("192.168.0.2:25000/debian", Ok(("192.168.0.2:25000", "debian", "latest")))]
#[case::non_hex_name_at_identifier_length("thisisthesongthatneverendsitgoesonandonandonthisisthesongthatnev", Ok(("docker.io", "library/thisisthesongthatneverendsitgoesonandonandonthisisthesongthatnev", "latest")))]
#[case::compressed_ipv6_with_port("[fc00::1]:5000/docker", Ok(("[fc00::1]:5000", "docker", "latest")))]
#[case::compressed_ipv6_with_port_and_namespace("[fc00::1]:5000/docker/docker", Ok(("[fc00::1]:5000", "docker/docker", "latest")))]
#[case::expanded_ipv6_with_port_and_library_path("[fc00:1:2:3:4:5:6:7]:5000/library/debian", Ok(("[fc00:1:2:3:4:5:6:7]:5000", "library/debian", "latest")))]
#[case::hex_name_with_hostname("docker.io/1a3f5e7d9c1b3a5f7e9d1c3b5a7f9e1d3c5b7a9f1e3d5d7c9b1a3f5e7d9c1b3a", Ok(("docker.io", "library/1a3f5e7d9c1b3a5f7e9d1c3b5a7f9e1d3c5b7a9f1e3d5d7c9b1a3f5e7d9c1b3a", "latest")))]
#[case::mixed_case_docker_as_host("Docker/docker", Ok(("Docker", "docker", "latest")))]
#[case::uppercase_docker_as_host("DOCKER/docker", Ok(("DOCKER", "docker", "latest")))]
#[case::url_with_scheme(
    "https://github.com/docker/docker",
    Err(ParseError::ReferenceInvalidFormat)
)]
#[case::uppercase_repository("docker/Docker", Err(ParseError::NameContainsUppercase))]
#[case::leading_repository_hyphen("-docker", Err(ParseError::ReferenceInvalidFormat))]
#[case::leading_namespace_hyphen("-docker/docker", Err(ParseError::ReferenceInvalidFormat))]
#[case::leading_hostname_hyphen(
    "-docker.io/docker/docker",
    Err(ParseError::ReferenceInvalidFormat)
)]
#[case::consecutive_slashes("docker///docker", Err(ParseError::ReferenceInvalidFormat))]
#[case::uppercase_repository_on_docker_hub(
    "docker.io/docker/Docker",
    Err(ParseError::NameContainsUppercase)
)]
#[case::consecutive_slashes_on_docker_hub(
    "docker.io/docker///docker",
    Err(ParseError::ReferenceInvalidFormat)
)]
#[case::ipv6_without_repository("[fc00::1]", Err(ParseError::ReferenceInvalidFormat))]
#[case::ipv6_with_port_but_no_repository("[fc00::1]:5000", Err(ParseError::ReferenceInvalidFormat))]
#[case::unbracketed_ipv6("fc00::1:5000/debian", Err(ParseError::ReferenceInvalidFormat))]
#[case::ipv6_with_zone("[fe80::1%eth0]:5000/debian", Err(ParseError::ReferenceInvalidFormat))]
#[case::ipv6_with_embedded_ipv4(
    "[2001:db8:3:4::192.0.2.33]:5000/debian",
    Err(ParseError::ReferenceInvalidFormat)
)]
#[case::bare_hex_identifier(
    "1a3f5e7d9c1b3a5f7e9d1c3b5a7f9e1d3c5b7a9f1e3d5d7c9b1a3f5e7d9c1b3a",
    Err(ParseError::ReferenceInvalidFormat)
)]
fn validate_reference_name(
    #[case] input: &str,
    #[case] expected: Result<(&str, &str, &str), ParseError>,
) {
    match expected {
        Ok((domain, path, tag)) => assert_normalized(input, domain, path, tag),
        Err(error) => assert_eq!(Reference::try_from(input), Err(error)),
    }
}

// TestValidateRemoteName: https://github.com/distribution/reference/blob/v0.6.0/normalize_test.go
#[rstest]
#[case::embedded_hyphen("docker-rules/docker", Ok(("docker.io", "docker-rules/docker", "latest")))]
#[case::multiple_hyphens("docker---rules/docker", Ok(("docker.io", "docker---rules/docker", "latest")))]
#[case::short_namespace("doc/docker", Ok(("docker.io", "doc/docker", "latest")))]
#[case::single_character_namespace("d/docker", Ok(("docker.io", "d/docker", "latest")))]
#[case::single_character_repository("jess/t", Ok(("docker.io", "jess/t", "latest")))]
#[case::consecutive_underscores("dock__er/docker", Ok(("docker.io", "dock__er/docker", "latest")))]
#[case::trailing_namespace_hyphen("docker-/docker", Err(ParseError::ReferenceInvalidFormat))]
#[case::leading_and_trailing_namespace_hyphens(
    "-docker-/docker",
    Err(ParseError::ReferenceInvalidFormat)
)]
#[case::only_underscores("____/____", Err(ParseError::ReferenceInvalidFormat))]
#[case::leading_underscores("_docker/_docker", Err(ParseError::ReferenceInvalidFormat))]
#[case::consecutive_periods("dock..er/docker", Err(ParseError::ReferenceInvalidFormat))]
#[case::underscore_before_period("dock_.er/docker", Err(ParseError::ReferenceInvalidFormat))]
#[case::hyphen_before_period("dock-.er/docker", Err(ParseError::ReferenceInvalidFormat))]
#[case::missing_repository("docker/", Err(ParseError::ReferenceInvalidFormat))]
#[case::namespace_too_long("this_is_not_a_valid_namespace_because_its_lenth_is_greater_than_255_this_is_not_a_valid_namespace_because_its_lenth_is_greater_than_255_this_is_not_a_valid_namespace_because_its_lenth_is_greater_than_255_this_is_not_a_valid_namespace_because_its_lenth_is_greater_than_255/docker", Err(ParseError::NameTooLong))]
fn validate_remote_name(
    #[case] input: &str,
    #[case] expected: Result<(&str, &str, &str), ParseError>,
) {
    match expected {
        Ok((domain, path, tag)) => assert_normalized(input, domain, path, tag),
        Err(error) => assert_eq!(Reference::try_from(input), Err(error)),
    }
}

// TestParseRepositoryInfo: https://github.com/distribution/reference/blob/v0.6.0/normalize_test.go
#[rstest]
#[case::localhost_single_component(
    "localhost/fooo",
    "localhost/fooo",
    Some("localhost/fooo"),
    "localhost",
    "fooo"
)]
#[case::localhost_nested_path(
    "localhost/fooo/bar",
    "localhost/fooo/bar",
    Some("localhost/fooo/bar"),
    "localhost",
    "fooo/bar"
)]
#[case::uppercase_local_host_single_component(
    "LOCALDOMAIN/fooo",
    "LOCALDOMAIN/fooo",
    Some("LOCALDOMAIN/fooo"),
    "LOCALDOMAIN",
    "fooo"
)]
#[case::uppercase_local_host_nested_path(
    "LOCALDOMAIN/fooo/bar",
    "LOCALDOMAIN/fooo/bar",
    Some("LOCALDOMAIN/fooo/bar"),
    "LOCALDOMAIN",
    "fooo/bar"
)]
#[case::namespace_with_legacy_hub_alias(
    "fooo/bar",
    "docker.io/fooo/bar",
    Some("index.docker.io/fooo/bar"),
    "docker.io",
    "fooo/bar"
)]
#[case::official_image_with_library_alias(
    "ubuntu",
    "docker.io/library/ubuntu",
    Some("library/ubuntu"),
    "docker.io",
    "library/ubuntu"
)]
#[case::nonlibrary_namespace(
    "nonlibrary/ubuntu",
    "docker.io/nonlibrary/ubuntu",
    None,
    "docker.io",
    "nonlibrary/ubuntu"
)]
#[case::library_as_repository(
    "other/library",
    "docker.io/other/library",
    None,
    "docker.io",
    "other/library"
)]
#[case::ipv4_with_port_and_nested_path(
    "127.0.0.1:8000/private/moonbase",
    "127.0.0.1:8000/private/moonbase",
    None,
    "127.0.0.1:8000",
    "private/moonbase"
)]
#[case::ipv4_with_port_and_single_component(
    "127.0.0.1:8000/privatebase",
    "127.0.0.1:8000/privatebase",
    None,
    "127.0.0.1:8000",
    "privatebase"
)]
#[case::dotted_host_with_nested_path(
    "example.com/private/moonbase",
    "example.com/private/moonbase",
    None,
    "example.com",
    "private/moonbase"
)]
#[case::dotted_host_with_single_component(
    "example.com/privatebase",
    "example.com/privatebase",
    None,
    "example.com",
    "privatebase"
)]
#[case::dotted_host_with_port_and_nested_path(
    "example.com:8000/private/moonbase",
    "example.com:8000/private/moonbase",
    None,
    "example.com:8000",
    "private/moonbase"
)]
#[case::dotted_host_with_port_and_single_component(
    "example.com:8000/privatebasee",
    "example.com:8000/privatebasee",
    None,
    "example.com:8000",
    "privatebasee"
)]
#[case::official_image_with_legacy_hub_alias(
    "ubuntu-12.04-base",
    "docker.io/library/ubuntu-12.04-base",
    Some("index.docker.io/library/ubuntu-12.04-base"),
    "docker.io",
    "library/ubuntu-12.04-base"
)]
#[case::official_image_with_explicit_hub_alias(
    "foo",
    "docker.io/library/foo",
    Some("docker.io/foo"),
    "docker.io",
    "library/foo"
)]
#[case::nested_library_path(
    "library/foo/bar",
    "docker.io/library/foo/bar",
    None,
    "docker.io",
    "library/foo/bar"
)]
#[case::nested_store_path(
    "store/foo/bar",
    "docker.io/store/foo/bar",
    None,
    "docker.io",
    "store/foo/bar"
)]
#[case::mixed_case_host("Foo/bar", "Foo/bar", None, "Foo", "bar")]
#[case::uppercase_host("FOO/bar", "FOO/bar", None, "FOO", "bar")]
fn parse_repository_info(
    #[case] familiar: &str,
    #[case] full: &str,
    #[case] ambiguous: Option<&str>,
    #[case] domain: &str,
    #[case] path: &str,
) {
    // Rust has no FamiliarName API, but all three spellings must parse the same way.
    for input in [Some(familiar), Some(full), ambiguous]
        .into_iter()
        .flatten()
    {
        assert_normalized(input, domain, path, "latest");
    }
}

// TestNormalizedSplitHostname: https://github.com/distribution/reference/blob/v0.6.0/normalize_test.go
#[rstest]
#[case::dotted_hostname("test.com/foo", "test.com", "foo")]
#[case::underscore_forces_path("test_com/foo", "docker.io", "test_com/foo")]
#[case::implicit_docker_hub_namespace("docker/migrator", "docker.io", "docker/migrator")]
#[case::dotted_hostname_with_port("test.com:8080/foo", "test.com:8080", "foo")]
#[case::hyphenated_hostname_with_port("test-com:8080/foo", "test-com:8080", "foo")]
#[case::bare_official_image("foo", "docker.io", "library/foo")]
#[case::punycode_hostname("xn--n3h.com/foo", "xn--n3h.com", "foo")]
#[case::punycode_hostname_with_port("xn--n3h.com:18080/foo", "xn--n3h.com:18080", "foo")]
#[case::explicit_docker_hub_official_image("docker.io/foo", "docker.io", "library/foo")]
#[case::explicit_docker_hub_library_path("docker.io/library/foo", "docker.io", "library/foo")]
#[case::explicit_docker_hub_nested_library_path(
    "docker.io/library/foo/bar",
    "docker.io",
    "library/foo/bar"
)]
fn normalized_split_hostname(#[case] input: &str, #[case] domain: &str, #[case] path: &str) {
    assert_normalized(input, domain, path, "latest");
}

fn assert_normalized(input: &str, domain: &str, path: &str, tag: &str) {
    let reference = Reference::try_from(input).unwrap();
    assert_eq!(reference.registry(), domain, "registry for {input:?}");
    assert_eq!(reference.repository(), path, "repository for {input:?}");
    // Unlike Go, Rust adds latest to references without a tag or digest.
    assert_eq!(reference.tag(), Some(tag), "tag for {input:?}");
    assert_eq!(reference.digest(), None, "digest for {input:?}");
    assert_eq!(reference.whole(), format!("{domain}/{path}:{tag}"));
}
