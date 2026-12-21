use super::*;
use rstest::rstest;

// TestDomainRegexp: https://github.com/distribution/reference/blob/v0.6.0/regexp_test.go
#[rstest]
#[case::hostname("test.com", true)]
#[case::numeric_port("test.com:10304", true)]
#[case::named_port("test.com:http", false)]
#[case::localhost("localhost", true)]
#[case::localhost_with_port("localhost:8080", true)]
#[case::single_character_host("a", true)]
#[case::single_character_labels("a.b", true)]
#[case::three_labels("ab.cd.com", true)]
#[case::embedded_hyphen_in_first_label("a-b.com", true)]
#[case::leading_hyphen_in_first_label("-ab.com", false)]
#[case::trailing_hyphen_in_first_label("ab-.com", false)]
#[case::embedded_hyphen_in_final_label("ab.c-om", true)]
#[case::leading_hyphen_in_final_label("ab.-com", false)]
#[case::trailing_hyphen_in_final_label("ab.com-", false)]
#[case::numeric_label_with_leading_zero("0101.com", true)]
#[case::alphanumeric_label_with_leading_zeros("001a.com", true)]
#[case::subdomain_with_port("b.gbc.io:443", true)]
#[case::subdomain_without_port("b.gbc.io", true)]
#[case::snowman_punycode("xn--n3h.com", true)]
#[case::uppercase_hostname("Asdf.com", true)]
#[case::ipv4("192.168.1.1:75050", true)]
#[case::ipv4_six_digit_port("192.168.1.1:750050", true)]
#[case::compressed_ipv6("[fd00:1:2::3]:75050", true)]
#[case::ipv6_missing_port_separator("[fd00:1:2::3]75050", false)]
#[case::ipv6_extra_port_separator("[fd00:1:2::3]::75050", false)]
#[case::ipv6_with_zone("[fd00:1:2::3%eth0]:75050", false)]
#[case::bracketed_hex_without_colon("[fd00123123123]:75050", true)]
#[case::expanded_ipv6("[2001:0db8:85a3:0000:0000:8a2e:0370:7334]:75050", true)]
#[case::expanded_ipv6_six_digit_port("[2001:0db8:85a3:0000:0000:8a2e:0370:7334]:750505", true)]
#[case::ipv6_without_brackets("fd00:1:2::3:75050", false)]
fn domain_regexp_matches(#[case] input: &str, #[case] expected: bool) {
    static REGEXP: OnceLock<Regex> = OnceLock::new();
    let regex = REGEXP.get_or_init(|| compile(&anchored(&domain_and_port())));
    assert_eq!(regex.captures_len(), 1);
    assert_eq!(regex.is_match(input), expected);
}

// TestFullNameRegexp: https://github.com/distribution/reference/blob/v0.6.0/regexp_test.go
#[rstest]
#[case::empty("", None)]
#[case::bare_name("short", Some([None, Some("short")]))]
#[case::simple_host_and_path("simple/name", Some([Some("simple"), Some("name")]))]
#[case::library_as_host_in_strict_name("library/ubuntu", Some([Some("library"), Some("ubuntu")]))]
#[case::host_and_two_component_path("docker/stevvooe/app", Some([Some("docker"), Some("stevvooe/app")]))]
#[case::many_path_components("aa/aa/aa/aa/aa/aa/aa/aa/aa/bb/bb/bb/bb/bb/bb", Some([Some("aa"), Some("aa/aa/aa/aa/aa/aa/aa/aa/bb/bb/bb/bb/bb/bb")]))]
#[case::repeated_path_components("aa/aa/bb/bb/bb", Some([Some("aa"), Some("aa/bb/bb/bb")]))]
#[case::single_character_components("a/a/a/a", Some([Some("a"), Some("a/a/a")]))]
#[case::trailing_slash("a/a/a/a/", None)]
#[case::double_slash("a//a/a", None)]
#[case::single_character_name("a", Some([None, Some("a")]))]
#[case::single_character_host("a/aa", Some([Some("a"), Some("aa")]))]
#[case::single_character_host_with_nested_path("a/aa/a", Some([Some("a"), Some("aa/a")]))]
#[case::dotted_name_without_path("foo.com", Some([None, Some("foo.com")]))]
#[case::dotted_host_with_empty_path("foo.com/", None)]
#[case::dotted_host_with_numeric_port("foo.com:8080/bar", Some([Some("foo.com:8080"), Some("bar")]))]
#[case::dotted_host_with_named_port("foo.com:http/bar", None)]
#[case::dotted_host("foo.com/bar", Some([Some("foo.com"), Some("bar")]))]
#[case::dotted_host_with_nested_path("foo.com/bar/baz", Some([Some("foo.com"), Some("bar/baz")]))]
#[case::localhost_with_port("localhost:8080/bar", Some([Some("localhost:8080"), Some("bar")]))]
#[case::hyphenated_subdomain("sub-dom1.foo.com/bar/baz/quux", Some([Some("sub-dom1.foo.com"), Some("bar/baz/quux")]))]
#[case::subdomain_with_nested_path("blog.foo.com/bar/baz", Some([Some("blog.foo.com"), Some("bar/baz")]))]
#[case::caret_in_bare_name("a^a", None)]
#[case::special_characters_in_path("aa/asdf$$^/aa", None)]
#[case::special_characters_in_first_component("asdf$$^/aa", None)]
#[case::hyphenated_host("aa-a/a", Some([Some("aa-a"), Some("a")]))]
#[case::long_name_with_short_components(&format!("{}a", "a/".repeat(128)), Some([Some("a"), Some(&format!("{}a", "a/".repeat(127)))]))]
#[case::trailing_hyphen_in_first_component("a-/a/a/a", None)]
#[case::trailing_hyphen_in_intermediate_path_component("foo.com/a-/a/a", None)]
#[case::leading_hyphen_in_first_component("-foo/bar", None)]
#[case::trailing_hyphen_in_final_path_component("foo/bar-", None)]
#[case::trailing_hyphen_before_slash("foo-/bar", None)]
#[case::leading_hyphen_in_path("foo/-bar", None)]
#[case::leading_underscore_in_first_component("_foo/bar", None)]
#[case::underscore_in_bare_name("foo_bar", Some([None, Some("foo_bar")]))]
#[case::underscore_in_dotted_bare_name("foo_bar.com", Some([None, Some("foo_bar.com")]))]
#[case::underscored_name_with_port_and_no_path("foo_bar.com:8080", None)]
#[case::underscored_host_with_port_and_path("foo_bar.com:8080/app", None)]
#[case::underscore_in_path("foo.com/foo_bar", Some([Some("foo.com"), Some("foo_bar")]))]
#[case::only_underscores("____/____", None)]
#[case::leading_underscore_in_both_components("_docker/_docker", None)]
#[case::trailing_underscore_in_both_components("docker_/docker_", None)]
#[case::dotted_path_component("b.gcr.io/test.example.com/my-app", Some([Some("b.gcr.io"), Some("test.example.com/my-app")]))]
#[case::snowman_punycode_host("xn--n3h.com/myimage", Some([Some("xn--n3h.com"), Some("myimage")]))]
#[case::whale_punycode_host("xn--7o8h.com/myimage", Some([Some("xn--7o8h.com"), Some("myimage")]))]
#[case::whale_punycode_path("example.com/xn--7o8h.com/myimage", Some([Some("example.com"), Some("xn--7o8h.com/myimage")]))]
#[case::single_and_double_underscores_in_path("example.com/some_separator__underscore/myimage", Some([Some("example.com"), Some("some_separator__underscore/myimage")]))]
#[case::leading_double_underscore_in_path("example.com/__underscore/myimage", None)]
#[case::leading_double_period_in_path("example.com/..dots/myimage", None)]
#[case::leading_period_in_path("example.com/.dots/myimage", None)]
#[case::embedded_double_period_in_path("example.com/nodouble..dots/myimage", None)]
#[case::embedded_double_period_in_path_upstream_repeat("example.com/nodouble..dots/myimage", None)]
#[case::trailing_period_before_slash("docker./docker", None)]
#[case::leading_period_before_slash(".docker/docker", None)]
#[case::trailing_hyphen_in_host_candidate("docker-/docker", None)]
#[case::leading_hyphen_in_host_candidate("-docker/docker", None)]
#[case::double_period_in_host_candidate("do..cker/docker", None)]
#[case::double_underscore_in_host_with_port("do__cker:8080/docker", None)]
#[case::double_underscore_forces_path_capture("do__cker/docker", Some([None, Some("do__cker/docker")]))]
#[case::dotted_path_component_upstream_repeat("b.gcr.io/test.example.com/my-app", Some([Some("b.gcr.io"), Some("test.example.com/my-app")]))]
#[case::periods_and_repeated_hyphens_in_path("registry.io/foo/project--id.module--name.ver---sion--name", Some([Some("registry.io"), Some("foo/project--id.module--name.ver---sion--name")]))]
#[case::uppercase_hostname("Asdf.com/foo/bar", Some([Some("Asdf.com"), Some("foo/bar")]))]
#[case::uppercase_remote_name("Foo/FarB", None)]
fn full_name_regexp_matches(#[case] input: &str, #[case] expected: Option<[Option<&str>; 2]>) {
    assert_captures(anchored_name_regexp(), input, expected);
}

// TestReferenceRegexp: https://github.com/distribution/reference/blob/v0.6.0/regexp_test.go
#[rstest]
#[case::tag_only("registry.com:8080/myapp:tag", Some([Some("registry.com:8080/myapp"), Some("tag"), None]))]
#[case::digest_only("registry.com:8080/myapp@sha256:be178c0543eb17f5f3043021c9e5fcf30285e557a4fc309cce97ff9ca6182912", Some([Some("registry.com:8080/myapp"), None, Some("sha256:be178c0543eb17f5f3043021c9e5fcf30285e557a4fc309cce97ff9ca6182912")]))]
#[case::tag_and_digest("registry.com:8080/myapp:tag2@sha256:be178c0543eb17f5f3043021c9e5fcf30285e557a4fc309cce97ff9ca6182912", Some([Some("registry.com:8080/myapp"), Some("tag2"), Some("sha256:be178c0543eb17f5f3043021c9e5fcf30285e557a4fc309cce97ff9ca6182912")]))]
#[case::digest_too_short("registry.com:8080/myapp@sha256:badbadbadbad", None)]
#[case::tilde_in_tag("registry.com:8080/myapp:invalid~tag", None)]
#[case::underscore_in_hostname_with_port("bad_hostname.com:8080/myapp:tag", None)]
#[case::port_like_tag_without_path("localhost:8080@sha256:be178c0543eb17f5f3043021c9e5fcf30285e557a4fc309cce97ff9ca6182912", Some([Some("localhost"), Some("8080"), Some("sha256:be178c0543eb17f5f3043021c9e5fcf30285e557a4fc309cce97ff9ca6182912")]))]
#[case::localhost_with_port_and_path("localhost:8080/name@sha256:be178c0543eb17f5f3043021c9e5fcf30285e557a4fc309cce97ff9ca6182912", Some([Some("localhost:8080/name"), None, Some("sha256:be178c0543eb17f5f3043021c9e5fcf30285e557a4fc309cce97ff9ca6182912")]))]
#[case::localhost_with_named_port(
    "localhost:http/name@sha256:be178c0543eb17f5f3043021c9e5fcf30285e557a4fc309cce97ff9ca6182912",
    None
)]
#[case::localhost_as_image_name("localhost@sha256:be178c0543eb17f5f3043021c9e5fcf30285e557a4fc309cce97ff9ca6182912", Some([Some("localhost"), None, Some("sha256:be178c0543eb17f5f3043021c9e5fcf30285e557a4fc309cce97ff9ca6182912")]))]
#[case::digest_missing_separator("registry.com:8080/myapp@bad", None)]
#[case::digest_starting_with_digit("registry.com:8080/myapp@2bad", None)]
#[case::no_optional_fields("repo", Some([Some("repo"), None, None]))]
fn reference_regexp_matches(#[case] input: &str, #[case] expected: Option<[Option<&str>; 3]>) {
    assert_captures(reference_regexp(), input, expected);
}

// TestIdentifierRegexp: https://github.com/distribution/reference/blob/v0.6.0/regexp_test.go
#[rstest]
#[case::lowercase_hex("da304e823d8ca2b9d863a3c897baeb852ba21ea9a9f1414736394ae7fcaf9821", Some([Some("da304e823d8ca2b9d863a3c897baeb852ba21ea9a9f1414736394ae7fcaf9821")]))]
#[case::uppercase_hex(
    "7EC43B381E5AEFE6E04EFB0B3F0693FF2A4A50652D64AEC573905F2DB5889A1C",
    None
)]
#[case::too_short("da304e823d8ca2b9d863a3c897baeb852ba21ea9a9f1414736394ae7fcaf", None)]
#[case::algorithm_prefix(
    "sha256:da304e823d8ca2b9d863a3c897baeb852ba21ea9a9f1414736394ae7fcaf9821",
    None
)]
#[case::too_long(
    "da304e823d8ca2b9d863a3c897baeb852ba21ea9a9f1414736394ae7fcaf98218482",
    None
)]
fn identifier_regexp_matches(#[case] input: &str, #[case] expected: Option<[Option<&str>; 1]>) {
    assert_captures(anchored_identifier_regexp(), input, expected);
}

fn assert_captures<const N: usize>(
    regex: &Regex,
    input: &str,
    expected: Option<[Option<&str>; N]>,
) {
    assert_eq!(regex.captures_len(), N + 1);
    let actual = regex.captures(input).map(|captures| {
        assert_eq!(captures.get(0).unwrap().as_str(), input);
        std::array::from_fn(|i| captures.get(i + 1).map(|m| m.as_str()))
    });
    assert_eq!(actual, expected);
}
