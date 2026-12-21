use super::*;

/// The rules that the OCI specs (distribution-spec and image-spec `v1.1.1`) give for
/// the parts of a reference, as anchored regular expressions. The tests compare the
/// parser with them. The name and tag are the distribution-spec's own regular
/// expressions; the digest is the image-spec grammar written as one. The specs have no
/// rule for the registry host, so hosts are not checked here.
mod spec {
    use regex::Regex;

    /// `<name>` in the [distribution-spec](https://github.com/opencontainers/distribution-spec/blob/v1.1.1/spec.md#pulling-manifests).
    pub const NAME: &str =
        r"^[a-z0-9]+((\.|_|__|-+)[a-z0-9]+)*(\/[a-z0-9]+((\.|_|__|-+)[a-z0-9]+)*)*$";
    /// A tag in the [distribution-spec](https://github.com/opencontainers/distribution-spec/blob/v1.1.1/spec.md#pulling-manifests).
    pub const TAG: &str = r"^[a-zA-Z0-9_][a-zA-Z0-9._-]{0,127}$";
    /// The digest grammar in the [image-spec](https://github.com/opencontainers/image-spec/blob/v1.1.1/descriptor.md#digests).
    pub const DIGEST: &str = r"^[a-z0-9]+([+._-][a-z0-9]+)*:[a-zA-Z0-9=_-]+$";

    pub fn name(s: &str) -> bool {
        Regex::new(NAME).unwrap().is_match(s)
    }

    pub fn tag(s: &str) -> bool {
        Regex::new(TAG).unwrap().is_match(s)
    }

    /// The digest grammar, plus the encoded format of the
    /// [registered algorithms](https://github.com/opencontainers/image-spec/blob/v1.1.1/descriptor.md#registered-algorithms).
    pub fn digest(s: &str) -> bool {
        let hex = |len: usize, encoded: &str| {
            encoded.len() == len
                && encoded
                    .bytes()
                    .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
        };
        Regex::new(DIGEST).unwrap().is_match(s)
            && match s.split_once(':') {
                Some(("sha256", encoded)) => hex(64, encoded),
                Some(("sha512", encoded)) => hex(128, encoded),
                _ => true,
            }
    }
}

/// Returns every string that can be made from the characters in `alphabet`, from the
/// empty string up to `max_len` characters long. For example, `['a', 'b']` with
/// `max_len` 2 gives "", "a", "b", "aa", "ab", "ba" and "bb".
fn all_strings(alphabet: &[char], max_len: usize) -> Vec<String> {
    let mut all = vec![String::new()];
    let mut last = vec![String::new()];
    for _ in 0..max_len {
        last = last
            .iter()
            .flat_map(|s| alphabet.iter().map(move |c| format!("{s}{c}")))
            .collect();
        all.extend(last.iter().cloned());
    }
    all
}

/// Like `assert_eq!`, but the failure message names the checked part of the result and
/// says which value was expected.
#[track_caller]
fn assert_field<T: PartialEq + std::fmt::Debug>(what: &str, input: &str, expected: T, actual: T) {
    assert!(
        expected == actual,
        "{what} of {input:?}: expected {expected:?}, got {actual:?}"
    );
}

/// Checks that `parse` accepts `input`, and returns the result.
#[track_caller]
fn assert_parses(parse: impl Fn(&str) -> Result<Reference, ParseError>, input: &str) -> Reference {
    parse(input).unwrap_or_else(|e| panic!("{input:?} should parse, but got {e:?}"))
}

/// Checks that `parse` rejects `input` with the `expected` error.
#[track_caller]
fn assert_rejected(
    parse: impl Fn(&str) -> Result<Reference, ParseError>,
    input: &str,
    expected: ParseError,
) {
    match parse(input) {
        Ok(r) => {
            panic!("{input:?} should be rejected with {expected:?}, but it parsed as {r:?}")
        }
        Err(e) => assert!(
            e == expected,
            "{input:?} should be rejected with {expected:?}, but got {e:?}"
        ),
    }
}

/// Describes a disagreement between a specification and our
/// code, for example `the spec regex for tags rejects ".a", but the reference pattern accepts it`.
/// Long inputs also get their length, which is hard to see otherwise.
fn disagree(input: &str, reference: &str, reference_accepts: bool, ours: &str) -> String {
    let verb = |accepts| if accepts { "accepts" } else { "rejects" };
    let length = match input.chars().count() {
        n if n > 40 => format!(" ({n} characters)"),
        _ => String::new(),
    };
    format!(
        "{reference} {} {input:?}{length}, but {ours} {} it",
        verb(reference_accepts),
        verb(!reference_accepts)
    )
}

mod parse {
    use super::*;
    use const_format::formatcp;
    use rstest::rstest;

    /// A valid sha256 digest (64 hex characters), for cases where its value does not
    /// matter.
    const SHA256: &str = "sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff";

    /// The invalid part of a rejected reference, for `parse_bad_reference`.
    #[derive(Debug)]
    enum Part {
        Name(String),
        Tag(String),
        Digest(String),
    }

    fn name(s: impl Into<String>) -> Option<Part> {
        Some(Part::Name(s.into()))
    }

    fn tag(s: impl Into<String>) -> Option<Part> {
        Some(Part::Tag(s.into()))
    }

    fn digest(s: impl Into<String>) -> Option<Part> {
        Some(Part::Digest(s.into()))
    }

    /// Parses each reference and checks the result. Each part of the result (repository,
    /// tag and digest) is also checked against the regular expressions in the OCI specs
    /// (the `spec` module).
    #[rstest]
    #[case::implicit_docker_hub(
        "busybox",
        "docker.io",
        "library/busybox",
        Some("latest"),
        None,
        "docker.io/library/busybox:latest"
    )]
    #[case::explicit_docker_hub(
        "docker.io/busybox",
        "docker.io",
        "library/busybox",
        Some("latest"),
        None,
        "docker.io/library/busybox:latest"
    )]
    #[case::docker_hub_namespace(
        "team/app",
        "docker.io",
        "team/app",
        Some("latest"),
        None,
        "docker.io/team/app:latest"
    )]
    #[case::invalid_host_kept_as_path(
        "my_registry.local/app",
        "",
        "my_registry.local/app",
        Some("latest"),
        None,
        "my_registry.local/app:latest"
    )]
    #[case::ipv6_loopback("[::1]/app", "[::1]", "app", Some("latest"), None, "[::1]/app:latest")]
    #[case::bracketed_hex_with_port(
        "[1]:5000/app",
        "[1]:5000",
        "app",
        Some("latest"),
        None,
        "[1]:5000/app:latest"
    )]
    #[case::tagged_hex_identifier(&format!("{}:tag", "f".repeat(64)), "docker.io", &format!("library/{}", "f".repeat(64)), Some("tag"), None, &format!("docker.io/library/{}:tag", "f".repeat(64)))]
    #[case::dotted_name_with_tag(
        "test.com:tag",
        "docker.io",
        "library/test.com",
        Some("tag"),
        None,
        "docker.io/library/test.com:tag"
    )]
    #[case::dotted_name_with_numeric_tag(
        "test.com:5000",
        "docker.io",
        "library/test.com",
        Some("5000"),
        None,
        "docker.io/library/test.com:5000"
    )]
    #[case::dotted_registry_with_tag(
        "test.com/repo:tag",
        "test.com",
        "repo",
        Some("tag"),
        None,
        "test.com/repo:tag"
    )]
    #[case::registry_with_port(
        "test:5000/repo",
        "test:5000",
        "repo",
        Some("latest"),
        None,
        "test:5000/repo:latest"
    )]
    #[case::registry_with_port_and_tag(
        "test:5000/repo:tag",
        "test:5000",
        "repo",
        Some("tag"),
        None,
        "test:5000/repo:tag"
    )]
    #[case::registry_with_port_and_digest(
        "test:5000/repo@sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        "test:5000",
        "repo",
        None,
        Some("sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"),
        "test:5000/repo@sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"
    )]
    #[case::registry_with_port_tag_and_digest("test:5000/repo:tag@sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff", "test:5000", "repo", Some("tag"), Some("sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"), "test:5000/repo:tag@sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff")]
    #[case::uppercase_tag(
        "lowercase:Uppercase",
        "docker.io",
        "library/lowercase",
        Some("Uppercase"),
        None,
        "docker.io/library/lowercase:Uppercase"
    )]
    #[case::subdomain_with_nested_path(
        "sub-dom1.foo.com/bar/baz/quux",
        "sub-dom1.foo.com",
        "bar/baz/quux",
        Some("latest"),
        None,
        "sub-dom1.foo.com/bar/baz/quux:latest"
    )]
    #[case::subdomain_with_nested_path_and_tag(
        "sub-dom1.foo.com/bar/baz/quux:some-long-tag",
        "sub-dom1.foo.com",
        "bar/baz/quux",
        Some("some-long-tag"),
        None,
        "sub-dom1.foo.com/bar/baz/quux:some-long-tag"
    )]
    #[case::dotted_path_and_tag(
        "b.gcr.io/test.example.com/my-app:test.example.com",
        "b.gcr.io",
        "test.example.com/my-app",
        Some("test.example.com"),
        None,
        "b.gcr.io/test.example.com/my-app:test.example.com"
    )]
    // ☃.com in punycode
    #[case::snowman_punycode(
        "xn--n3h.com/myimage:xn--n3h.com",
        "xn--n3h.com",
        "myimage",
        Some("xn--n3h.com"),
        None,
        "xn--n3h.com/myimage:xn--n3h.com"
    )]
    // 🐳.com in punycode
    #[case::whale_punycode_with_sha512("xn--7o8h.com/myimage:xn--7o8h.com@sha512:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff", "xn--7o8h.com", "myimage", Some("xn--7o8h.com"), Some("sha512:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"), "xn--7o8h.com/myimage:xn--7o8h.com@sha512:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff")]
    #[case::underscored_dotted_name_with_tag(
        "foo_bar.com:8080",
        "docker.io",
        "library/foo_bar.com",
        Some("8080"),
        None,
        "docker.io/library/foo_bar.com:8080"
    )]
    #[case::underscored_dotted_path_with_tag(
        "foo/foo_bar.com:8080",
        "docker.io",
        "foo/foo_bar.com",
        Some("8080"),
        None,
        "docker.io/foo/foo_bar.com:8080"
    )]
    #[case::namespaced_version_tag(
        "opensuse/leap:15.3",
        "docker.io",
        "opensuse/leap",
        Some("15.3"),
        None,
        "docker.io/opensuse/leap:15.3"
    )]
    // An uppercase first component is treated as a domain, as in Go, so this is
    // accepted with "Uppercase" as the registry:
    // https://github.com/distribution/reference/blob/v0.6.0/normalize.go#L152-L155
    #[case::uppercase_first_component_as_registry(
        "Uppercase/lowercase:tag",
        "Uppercase",
        "lowercase",
        Some("tag"),
        None,
        "Uppercase/lowercase:tag"
    )]
    #[case::localhost_registry(
        "localhost/app",
        "localhost",
        "app",
        Some("latest"),
        None,
        "localhost/app:latest"
    )]
    #[case::legacy_docker_hub(
        "index.docker.io/busybox",
        "docker.io",
        "library/busybox",
        Some("latest"),
        None,
        "docker.io/library/busybox:latest"
    )]
    #[case::mixed_path_separators(
        "a--b/c__d.e_f",
        "docker.io",
        "a--b/c__d.e_f",
        Some("latest"),
        None,
        "docker.io/a--b/c__d.e_f:latest"
    )]
    // As in Go, if the first component is not a valid domain, the whole name is the path:
    // https://github.com/distribution/reference/blob/v0.6.0/reference.go#L200-L207
    #[case::dotted_underscore_prefix_kept_as_path(
        "foo.bar_baz/x",
        "",
        "foo.bar_baz/x",
        Some("latest"),
        None,
        "foo.bar_baz/x:latest"
    )]
    // IPv6 registry hosts.
    #[case::ipv6_loopback_repository(
        "[::1]/repo",
        "[::1]",
        "repo",
        Some("latest"),
        None,
        "[::1]/repo:latest"
    )]
    #[case::ipv6_loopback_with_port(
        "[::1]:5000/repo",
        "[::1]:5000",
        "repo",
        Some("latest"),
        None,
        "[::1]:5000/repo:latest"
    )]
    #[case::compressed_ipv6(
        "[2001:db8::1]/repo",
        "[2001:db8::1]",
        "repo",
        Some("latest"),
        None,
        "[2001:db8::1]/repo:latest"
    )]
    #[case::expanded_ipv6_with_tag(
        "[2001:db8:1:2:3:4:5:6]/repo:tag",
        "[2001:db8:1:2:3:4:5:6]",
        "repo",
        Some("tag"),
        None,
        "[2001:db8:1:2:3:4:5:6]/repo:tag"
    )]
    #[case::compressed_ipv6_with_port(
        "[2001:db8::1]:5000/repo",
        "[2001:db8::1]:5000",
        "repo",
        Some("latest"),
        None,
        "[2001:db8::1]:5000/repo:latest"
    )]
    #[case::compressed_ipv6_with_port_and_tag(
        "[2001:db8::1]:5000/repo:tag",
        "[2001:db8::1]:5000",
        "repo",
        Some("tag"),
        None,
        "[2001:db8::1]:5000/repo:tag"
    )]
    #[case::ipv6_with_trailing_compression(
        "[2001:db8::]:5000/repo",
        "[2001:db8::]:5000",
        "repo",
        Some("latest"),
        None,
        "[2001:db8::]:5000/repo:latest"
    )]
    #[case::uppercase_ipv6_with_port_and_tag(
        "[2001:DB8::1]:443/org/app:1.0",
        "[2001:DB8::1]:443",
        "org/app",
        Some("1.0"),
        None,
        "[2001:DB8::1]:443/org/app:1.0"
    )]
    #[case::ipv6_with_digest(formatcp!("[2001:db8::1]:5000/repo@{SHA256}"), "[2001:db8::1]:5000", "repo", None, Some(SHA256), formatcp!("[2001:db8::1]:5000/repo@{SHA256}"))]
    #[case::ipv6_with_tag_and_digest(formatcp!("[2001:db8::1]:5000/repo:tag@{SHA256}"), "[2001:db8::1]:5000", "repo", Some("tag"), Some(SHA256), formatcp!("[2001:db8::1]:5000/repo:tag@{SHA256}"))]
    // Tags may contain uppercase letters, `_`, `.` and `-`, and may start with `_`.
    #[case::single_uppercase_tag(
        "registry.test/image:A",
        "registry.test",
        "image",
        Some("A"),
        None,
        "registry.test/image:A"
    )]
    #[case::single_underscore_tag(
        "registry.test/image:_",
        "registry.test",
        "image",
        Some("_"),
        None,
        "registry.test/image:_"
    )]
    #[case::tag_with_period_hyphen_and_underscore(
        "registry.test/image:tag.with-dash_",
        "registry.test",
        "image",
        Some("tag.with-dash_"),
        None,
        "registry.test/image:tag.with-dash_"
    )]
    fn parse_good_reference(
        #[case] input: &str,
        #[case] registry: &str,
        #[case] repository: &str,
        #[case] tag: Option<&str>,
        #[case] digest: Option<&str>,
        #[case] whole: &str,
    ) {
        println!("input: {}", input);
        let reference = assert_parses(|s| Reference::try_from(s), input);
        println!("{} -> {:?}", input, reference);
        assert_field("registry", input, registry, reference.registry());
        assert_field("repository", input, repository, reference.repository());
        assert_field("tag", input, tag, reference.tag());
        assert_field("digest", input, digest, reference.digest());
        assert_field("whole()", input, whole, &reference.whole());
        assert!(
            spec::name(reference.repository()),
            "the spec regex rejects the repository {:?} of {input:?}",
            reference.repository()
        );
        if let Some(tag) = reference.tag() {
            assert!(
                spec::tag(tag),
                "the spec regex rejects the tag {tag:?} of {input:?}"
            );
        }
        if let Some(digest) = reference.digest() {
            assert!(
                spec::digest(digest),
                "the spec rules reject the digest {digest:?} of {input:?}"
            );
        }
    }

    /// Checks that each reference is rejected with the expected error.
    ///
    /// The last column names the invalid part of the reference, and the test checks that
    /// the regular expressions in the OCI specs (the `spec` module) reject that part too.
    /// `None` means the specs have no rule for what fails, such as the host, the length
    /// limit, or a rule that is only in Go.
    #[rstest]
    #[case::empty_reference("", ParseError::NameEmpty, name(""))]
    #[case::tag_without_name(":justtag", ParseError::ReferenceInvalidFormat, name(""))]
    #[case::digest_without_name(
        "@sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        ParseError::ReferenceInvalidFormat,
        name("")
    )]
    #[case::short_sha256(
        "repo@sha256:ffffffffffffffffffffffffffffffffff",
        ParseError::DigestInvalidLength,
        digest("sha256:ffffffffffffffffffffffffffffffffff")
    )]
    #[case::unknown_digest_algorithm(
        "validname@invaliddigest:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        ParseError::DigestUnsupported,
        None
    )]
    #[case::uppercase_bare_name(
        "Uppercase:tag",
        ParseError::NameContainsUppercase,
        name("Uppercase")
    )]
    #[case::uppercase_remote_path(
        "test:5000/Uppercase/lowercase:tag",
        ParseError::NameContainsUppercase,
        name("Uppercase/lowercase")
    )]
    #[case::repository_too_long(&"a".repeat(256), ParseError::NameTooLong, None)]
    #[case::special_characters_in_path(
        "aa/asdf$$^/aa",
        ParseError::ReferenceInvalidFormat,
        name("aa/asdf$$^/aa")
    )]
    // Invalid hosts.
    #[case::unclosed_ipv6("[::1/app", ParseError::ReferenceInvalidFormat, None)]
    #[case::invalid_ipv6_hex("[::g]/app", ParseError::ReferenceInvalidFormat, None)]
    #[case::leading_hostname_hyphen("-a.com/app", ParseError::ReferenceInvalidFormat, None)]
    // Unicode domains are not supported.
    #[case::unicode_hostname("bücher.example/app", ParseError::ReferenceInvalidFormat, None)]
    #[case::snowman_hostname("☃.com/myimage", ParseError::ReferenceInvalidFormat, None)]
    // A 64 character hex name is an image ID.
    #[case::bare_hex_identifier(&"f".repeat(64), ParseError::ReferenceInvalidFormat, None)]
    // go-digest requires lowercase hex: https://github.com/opencontainers/go-digest/blob/v1.0.0/algorithm.go#L58-L62
    #[case::uppercase_sha256_hex(&format!("repo@sha256:{}", "F".repeat(64)), ParseError::DigestInvalidFormat, digest(format!("sha256:{}", "F".repeat(64))))]
    // Only sha256, sha384 and sha512 are supported.
    #[case::unsupported_md5(
        "repo@md5:ffffffffffffffffffffffffffffffff",
        ParseError::DigestUnsupported,
        None
    )]
    // Go checks for uppercase up to the first ':', which includes "@Sha256" here:
    // https://github.com/distribution/reference/blob/v0.6.0/normalize.go#L62-L69
    #[case::uppercase_algorithm_without_tag(&format!("repo@Sha256:{}", "f".repeat(64)), ParseError::NameContainsUppercase, digest(format!("Sha256:{}", "f".repeat(64))))]
    // The same with a domain: "@SHA256" is still before the first ':'.
    #[case::uppercase_algorithm_without_tag_on_docker_hub(&format!("docker.io/repo@SHA256:{}", "f".repeat(64)), ParseError::NameContainsUppercase, digest(format!("SHA256:{}", "f".repeat(64))))]
    // Here the first ':' comes before the digest, so the uppercase check passes and
    // the digest is rejected instead.
    #[case::uppercase_algorithm_after_tag(&format!("repo:tag@Sha256:{}", "f".repeat(64)), ParseError::DigestInvalidFormat, digest(format!("Sha256:{}", "f".repeat(64))))]
    // A sha512-length value for sha256.
    #[case::sha512_length_for_sha256(&format!("repo@sha256:{}", "f".repeat(128)), ParseError::DigestInvalidLength, digest(format!("sha256:{}", "f".repeat(128))))]
    // go-digest checks the length for each algorithm, including sha384, which the
    // image-spec does not register.
    #[case::sha256_length_for_sha384(&format!("repo@sha384:{}", "f".repeat(64)), ParseError::DigestInvalidLength, None)]
    #[case::sha512_too_long(&format!("repo@sha512:{}", "f".repeat(130)), ParseError::DigestInvalidLength, digest(format!("sha512:{}", "f".repeat(130))))]
    // An unknown algorithm is unsupported, and a wrong length is reported before
    // uppercase hex. In Go, an algorithm must start with a letter, but the image-spec
    // also allows a digit.
    #[case::unsupported_compound_algorithm(&format!("repo@sha256+b64u:{}", "f".repeat(64)), ParseError::DigestUnsupported, None)]
    #[case::uppercase_sha256_hex_with_wrong_length(&format!("repo@sha256:{}", "F".repeat(63)), ParseError::DigestInvalidLength, digest(format!("sha256:{}", "F".repeat(63))))]
    #[case::algorithm_starts_with_digit(&format!("repo@2a:{}", "f".repeat(32)), ParseError::ReferenceInvalidFormat, None)]
    // Only ASCII letters count as uppercase. Go lowercases with `strings.ToLower`,
    // so it returns `NameContainsUppercase` for the Kelvin sign (U+212A), `İ` and `É`:
    // https://github.com/distribution/reference/blob/v0.6.0/reference.go#L192
    // https://github.com/distribution/reference/blob/v0.6.0/normalize.go#L67
    #[case::kelvin_sign_tag("repo:\u{212A}", ParseError::ReferenceInvalidFormat, tag("\u{212A}"))]
    #[case::dotted_capital_i_tag(
        "repo:\u{0130}",
        ParseError::ReferenceInvalidFormat,
        tag("\u{0130}")
    )]
    #[case::accent_in_repository("É", ParseError::ReferenceInvalidFormat, name("É"))]
    #[case::kelvin_sign_in_first_component(
        "\u{212A}/app",
        ParseError::ReferenceInvalidFormat,
        name("\u{212A}/app")
    )]
    // IPv6 hosts require a repository path, and zone identifiers (`%eth0`) and dotted
    // IPv4 notation such as `::ffff:192.0.2.128` are not allowed. Bracketed hex
    // without a ':' (`[abcdef]`) is not recognized as a domain, so it is parsed as a
    // Docker Hub path and rejected.
    #[case::ipv6_without_path(
        "[2001:db8::1]",
        ParseError::ReferenceInvalidFormat,
        name("[2001:db8::1]")
    )]
    #[case::ipv6_with_port_but_no_path(
        "[2001:db8::1]:5000",
        ParseError::ReferenceInvalidFormat,
        name("[2001:db8::1]")
    )]
    #[case::ipv6_with_tag_but_no_path(
        "[2001:db8::1]:tag",
        ParseError::ReferenceInvalidFormat,
        name("[2001:db8::1]")
    )]
    #[case::ipv6_with_zone("[fe80::1%eth0]:5000/repo", ParseError::ReferenceInvalidFormat, None)]
    #[case::ipv6_with_ipv4("[::ffff:192.0.2.128]/repo", ParseError::ReferenceInvalidFormat, None)]
    #[case::bracketed_hex_without_port(
        "[abcdef]/repo",
        ParseError::ReferenceInvalidFormat,
        name("[abcdef]/repo")
    )]
    #[case::bracketed_digit_without_port(
        "[1]/app",
        ParseError::ReferenceInvalidFormat,
        name("[1]/app")
    )]
    #[case::cyrillic_tag("image:тег", ParseError::ReferenceInvalidFormat, tag("тег"))]
    #[case::kelvin_sign_after_image_name("image:K", ParseError::ReferenceInvalidFormat, tag("K"))]
    #[case::digest_below_reference_minimum(&format!("repo@sha256:{}", "f".repeat(31)), ParseError::ReferenceInvalidFormat, None)]
    #[case::digest_at_reference_minimum(&format!("repo@sha256:{}", "f".repeat(32)), ParseError::DigestInvalidLength, None)]
    // Valid under the generic go-digest grammar, but not inside a reference.
    #[case::generic_digest_only(
        "repo@sha256+b64:LCa0a2j_xo_5m0U8HTBBNBNCLXBkg7-g-YpeiGJm564",
        ParseError::ReferenceInvalidFormat,
        None
    )]
    #[case::invalid_tag_before_digest_validation(&format!("repo:-bad@sha256:{}", "F".repeat(63)), ParseError::ReferenceInvalidFormat, tag("-bad"))]
    #[case::path_length_before_digest_validation(&format!("example.com/{}@sha256:{}", "a".repeat(256), "F".repeat(63)), ParseError::NameTooLong, None)]
    // Tags must be ASCII (`\w` in Go is ASCII only), must not start with `.` or `-`,
    // and are at most 128 characters long: https://pkg.go.dev/regexp/syntax
    #[case::tag_starts_with_hyphen(
        "registry.test/image:-tag",
        ParseError::ReferenceInvalidFormat,
        tag("-tag")
    )]
    #[case::tag_starts_with_period(
        "registry.test/image:.tag",
        ParseError::ReferenceInvalidFormat,
        tag(".tag")
    )]
    #[case::cyrillic_tag_with_registry(
        "registry.test/image:тег",
        ParseError::ReferenceInvalidFormat,
        tag("тег")
    )]
    #[case::cjk_tag(
        "registry.test/image:標籤",
        ParseError::ReferenceInvalidFormat,
        tag("標籤")
    )]
    #[case::tag_too_long(&format!("registry.test/image:{}", "x".repeat(129)), ParseError::ReferenceInvalidFormat, tag("x".repeat(129)))]
    fn parse_bad_reference(
        #[case] input: &str,
        #[case] err: ParseError,
        #[case] rejected: Option<Part>,
    ) {
        assert_rejected(|s| Reference::try_from(s), input, err);
        let (part, spec_accepts) = match &rejected {
            Some(Part::Name(name)) => (name, spec::name(name)),
            Some(Part::Tag(tag)) => (tag, spec::tag(tag)),
            Some(Part::Digest(digest)) => (digest, spec::digest(digest)),
            None => return,
        };
        assert!(
            input.contains(part.as_str()),
            "the test case is wrong: {part:?} is not part of {input:?}"
        );
        assert!(
            !spec_accepts,
            "{rejected:?} is marked as the invalid part of {input:?}, but the spec accepts it"
        );
    }

    /// go-digest v1.0.0 also accepts sha384 digests, which the image-spec does not
    /// register.
    #[test]
    fn parse_sha384_digest() {
        let digest = format!("sha384:{}", "f".repeat(96));
        let input = format!("repo@{digest}");
        let reference = assert_parses(|s| Reference::try_from(s), &input);
        assert_eq!(reference.registry(), "docker.io");
        assert_eq!(reference.repository(), "library/repo");
        assert_eq!(reference.tag(), None);
        assert_eq!(reference.digest(), Some(digest.as_str()));
        assert_eq!(reference.whole(), format!("docker.io/library/{input}"));
    }

    #[rstest]
    #[case::nested_path(&format!("a/{}", "a".repeat(253)), &format!("a/{}", "a".repeat(253)))]
    #[case::explicit_docker_hub_path(&format!("docker.io/{}/a", "a".repeat(253)), &format!("{}/a", "a".repeat(253)))]
    #[case::library_prefix_at_limit(&"a".repeat(247), &format!("library/{}", "a".repeat(247)))]
    fn parse_name_max_length(#[case] input: &str, #[case] path: &str) {
        let reference = assert_parses(|s| Reference::try_from(s), input);
        assert_eq!(path.len(), 255);
        assert_eq!(reference.registry(), "docker.io");
        assert_eq!(reference.repository(), path);
        assert_eq!(reference.tag(), Some("latest"));
        assert_eq!(reference.digest(), None);
        assert_eq!(reference.whole(), format!("docker.io/{path}:latest"));
    }

    #[rstest]
    #[case::nested_path_over_limit(&format!("a/{}", "a".repeat(254)))]
    // The length includes the "library/" prefix added for Docker Hub, as in Go:
    // https://github.com/distribution/reference/blob/v0.6.0/reference.go#L209
    #[case::library_prefix_over_limit(&"a".repeat(248))]
    fn parse_name_too_long(#[case] input: &str) {
        assert_rejected(|s| Reference::try_from(s), input, ParseError::NameTooLong);
    }

    #[test]
    fn parse_tag_max_length() {
        let tag = "x".repeat(128);
        let input = format!("registry.test/image:{tag}");
        let reference = assert_parses(|s| Reference::try_from(s), &input);
        assert_field("registry", &input, "registry.test", reference.registry());
        assert_field("repository", &input, "image", reference.repository());
        assert_field("tag", &input, Some(tag.as_str()), reference.tag());
        assert_field("digest", &input, None, reference.digest());
        assert_field("whole()", &input, &input, &reference.whole());
    }

    #[rstest]
    #[case::implicit_docker_hub(
        "busybox",
        "docker.io",
        "index.docker.io",
        "docker.io/library/busybox:latest"
    )]
    #[case::dotted_registry("test.com/repo:tag", "test.com", "test.com", "test.com/repo:tag")]
    #[case::empty_registry("my_registry.local/app", "", "", "my_registry.local/app:latest")]
    #[case::uppercase_registry("Foo/bar", "Foo", "Foo", "Foo/bar:latest")]
    #[case::registry_with_port("test:5000/repo", "test:5000", "test:5000", "test:5000/repo:latest")]
    #[case::nested_path(
        "sub-dom1.foo.com/bar/baz/quux",
        "sub-dom1.foo.com",
        "sub-dom1.foo.com",
        "sub-dom1.foo.com/bar/baz/quux:latest"
    )]
    #[case::dotted_path_and_tag(
        "b.gcr.io/test.example.com/my-app:test.example.com",
        "b.gcr.io",
        "b.gcr.io",
        "b.gcr.io/test.example.com/my-app:test.example.com"
    )]
    fn test_mirror_registry(
        #[case] input: &str,
        #[case] registry: &str,
        #[case] resolved_registry: &str,
        #[case] whole: &str,
    ) {
        let mut reference = Reference::try_from(input).expect("could not parse reference");
        assert_eq!(resolved_registry, reference.resolve_registry());
        assert_eq!(registry, reference.registry());
        assert_eq!(None, reference.namespace());
        assert_eq!(whole, reference.whole());

        reference.set_mirror_registry("docker.mirror.io".to_owned());
        assert_eq!("docker.mirror.io", reference.resolve_registry());
        assert_eq!(registry, reference.registry());
        assert_eq!(Some(registry), reference.namespace());
        assert_eq!(whole, reference.whole());
    }

    #[rstest]
    #[case::tag_and_digest(
            "docker.io/foo/bar:1.2@sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "docker.io",
            "foo/bar",
            "1.2",
            "sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"
        )]
    fn test_create_reference_from_tag_and_digest(
        #[case] expected: &str,
        #[case] registry: &str,
        #[case] repository: &str,
        #[case] tag: &str,
        #[case] digest: &str,
    ) {
        let reference = Reference::with_tag_and_digest(
            registry.to_string(),
            repository.to_string(),
            tag.to_string(),
            digest.to_string(),
        );
        assert_eq!(expected, reference.to_string());
    }
}

/// Checks the parser against the regular expressions in the OCI specs.
///
/// Inputs are all short strings made from a few chosen characters, so these tests are
/// deterministic.
mod spec_regex {
    use super::*;
    use regex::Regex;

    use super::spec::{DIGEST as SPEC_DIGEST, NAME as SPEC_NAME, TAG as SPEC_TAG};

    #[test]
    fn name_matches_spec() {
        let spec = Regex::new(SPEC_NAME).unwrap();
        let alphabet = ['a', '0', 'A', '.', '_', '-', '/', 'é'];
        for s in all_strings(&alphabet, 7) {
            let spec_accepts = spec.is_match(&s);
            assert!(
                spec_accepts == regexp::reference_regexp().is_match(&format!("host:1/{s}")),
                "{}",
                disagree(
                    &s,
                    "the spec regex for <name>",
                    spec_accepts,
                    "the reference pattern"
                )
            );
        }
    }

    #[test]
    fn tag_matches_spec() {
        let spec = Regex::new(SPEC_TAG).unwrap();
        let alphabet = ['a', 'Z', '0', '_', '.', '-', ':', '/', 'é'];
        let mut inputs = all_strings(&alphabet, 6);
        for len in [127, 128, 129] {
            inputs.push("a".repeat(len));
            inputs.push(format!("{}é", "a".repeat(len - 1)));
        }
        for s in inputs {
            let spec_accepts = spec.is_match(&s);
            assert!(
                spec_accepts == regexp::reference_regexp().is_match(&format!("host:1/repo:{s}")),
                "{}",
                disagree(
                    &s,
                    "the spec regex for tags",
                    spec_accepts,
                    "the reference pattern"
                )
            );
        }
    }

    #[test]
    fn digest_matches_spec() {
        let spec = Regex::new(SPEC_DIGEST).unwrap();
        let hex = |len| Regex::new(&format!("^[a-f0-9]{{{len}}}$")).unwrap();
        let (sha256, sha384, sha512) = (hex(64), hex(96), hex(128));

        let mut algorithms = all_strings(&['s', 'A', '2', '+', '.', '_', '-', ':'], 4);
        algorithms.extend(
            [
                "sha256",
                "sha384",
                "sha512",
                "Sha256",
                "SHA512",
                "sha256+b64u",
                "blake3",
            ]
            .map(String::from),
        );
        let mut encoded = Vec::new();
        for len in [31, 32, 63, 64, 65, 96, 128, 129] {
            encoded.push("f".repeat(len));
            for c in ['0', '9', 'a', 'g', 'A', 'F', '=', '_', '-', ':', '@', 'é'] {
                for i in [0, len / 2, len - 1] {
                    let mut e: Vec<char> = "f".repeat(len).chars().collect();
                    e[i] = c;
                    encoded.push(e.into_iter().collect());
                }
            }
        }

        for algorithm in &algorithms {
            for encoded in &encoded {
                let d = format!("{algorithm}:{encoded}");
                let ours = parse_strict(&format!("repo@{d}")).is_ok();
                let in_spec = spec.is_match(&d)
                    && match algorithm.as_str() {
                        "sha256" => sha256.is_match(encoded),
                        "sha512" => sha512.is_match(encoded),
                        // Not in the image-spec, but accepted by go-digest v1.0.0:
                        // https://github.com/opencontainers/go-digest/blob/v1.0.0/algorithm.go#L52
                        "sha384" => sha384.is_match(encoded),
                        // Other algorithms, such as `blake3`, may be valid in a
                        // descriptor but are not supported in a reference:
                        // https://github.com/opencontainers/image-spec/blob/v1.1.1/descriptor.md#registered-algorithms
                        _ => false,
                    };
                assert!(
                    in_spec == ours,
                    "{}",
                    disagree(
                        &d,
                        "the image-spec digest grammar (plus sha384)",
                        in_spec,
                        "the strict parser"
                    )
                );

                #[cfg(feature = "image")]
                if ours {
                    if let Err(e) = d.parse::<crate::image::Digest>() {
                        panic!("{d:?} is valid in a reference, but image::Digest rejects it: {e}");
                    }
                }
            }
        }
    }

    /// Every accepted reference has a repository, tag and digest that the specs
    /// accept, and parses again to the same reference.
    #[test]
    fn parsed_parts_match_spec() {
        let (name, tag, digest) = (
            Regex::new(SPEC_NAME).unwrap(),
            Regex::new(SPEC_TAG).unwrap(),
            Regex::new(SPEC_DIGEST).unwrap(),
        );
        let alphabet = ['a', '0', 'A', '.', '_', '-', '/', ':', '@'];
        let suffixes = ["", ":v1", &format!("@sha256:{}", "f".repeat(64))];
        let mut accepted = 0;
        for s in all_strings(&alphabet, 6) {
            for suffix in suffixes {
                let input = format!("{s}{suffix}");
                let Ok(r) = Reference::try_from(input.as_str()) else {
                    continue;
                };
                accepted += 1;
                assert!(
                    name.is_match(r.repository()),
                    "{input:?} parses as {r:?}, but the spec regex rejects its repository"
                );
                assert!(
                    r.tag().is_none_or(|t| tag.is_match(t)),
                    "{input:?} parses as {r:?}, but the spec regex rejects its tag"
                );
                assert!(
                    r.digest().is_none_or(|d| digest.is_match(d)),
                    "{input:?} parses as {r:?}, but the spec regex rejects its digest"
                );
                let whole = r.whole();
                let reparsed = Reference::try_from(whole.as_str());
                assert!(
                    reparsed.as_ref() == Ok(&r),
                    "{input:?} parses as {r:?}, but its whole() {whole:?} parses as {reparsed:?}"
                );
            }
        }
        // Make sure the alphabet produces enough valid references to mean something.
        assert!(
            accepted > 10_000,
            "only {accepted} inputs are valid references, too few for this test to mean much"
        );
    }
}

// Go tests for parsing without Docker Hub normalization.
mod strict {
    use super::{parse_strict, ParseError};
    use rstest::rstest;

    type Parts<'a> = (&'a str, &'a str, Option<&'a str>, Option<&'a str>);

    // TestReferenceParse: https://github.com/distribution/reference/blob/v0.6.0/reference_test.go
    #[rstest]
    #[case::bare_name_with_underscore("test_com", Ok(("", "test_com", None, None)))]
    #[case::dotted_name_with_tag("test.com:tag", Ok(("", "test.com", Some("tag"), None)))]
    #[case::dotted_name_with_numeric_tag("test.com:5000", Ok(("", "test.com", Some("5000"), None)))]
    #[case::dotted_registry_with_tag("test.com/repo:tag", Ok(("test.com", "repo", Some("tag"), None)))]
    #[case::registry_with_port("test:5000/repo", Ok(("test:5000", "repo", None, None)))]
    #[case::registry_with_port_and_tag("test:5000/repo:tag", Ok(("test:5000", "repo", Some("tag"), None)))]
    #[case::registry_with_port_and_digest("test:5000/repo@sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff", Ok(("test:5000", "repo", None, Some("sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"))))]
    #[case::registry_with_port_tag_and_digest("test:5000/repo:tag@sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff", Ok(("test:5000", "repo", Some("tag"), Some("sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"))))]
    #[case::registry_with_port_upstream_repeat("test:5000/repo", Ok(("test:5000", "repo", None, None)))]
    #[case::empty_reference("", Err(ParseError::NameEmpty))]
    #[case::tag_without_name(":justtag", Err(ParseError::ReferenceInvalidFormat))]
    #[case::digest_without_name(
        "@sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Err(ParseError::ReferenceInvalidFormat)
    )]
    #[case::digest_with_wrong_length(
        "repo@sha256:ffffffffffffffffffffffffffffffffff",
        Err(ParseError::DigestInvalidLength)
    )]
    #[case::unknown_digest_algorithm(
        "validname@invaliddigest:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Err(ParseError::DigestUnsupported)
    )]
    #[case::uppercase_bare_name("Uppercase:tag", Err(ParseError::NameContainsUppercase))]
    #[case::uppercase_remote_path(
        "test:5000/Uppercase/lowercase:tag",
        Err(ParseError::NameContainsUppercase)
    )]
    #[case::uppercase_tag("lowercase:Uppercase", Ok(("", "lowercase", Some("Uppercase"), None)))]
    #[case::path_over_limit(&format!("domain/{}:tag", "a".repeat(256)), Err(ParseError::NameTooLong))]
    #[case::tag_not_counted_in_path_limit(&format!("{}a:tag-puts-this-over-max", "a/".repeat(127)), Ok(("a", &format!("{}a", "a/".repeat(126)) as &str, Some("tag-puts-this-over-max"), None)))]
    #[case::invalid_path_characters("aa/asdf$$^/aa", Err(ParseError::ReferenceInvalidFormat))]
    #[case::hyphenated_subdomain_with_nested_path("sub-dom1.foo.com/bar/baz/quux", Ok(("sub-dom1.foo.com", "bar/baz/quux", None, None)))]
    #[case::hyphenated_subdomain_with_long_tag("sub-dom1.foo.com/bar/baz/quux:some-long-tag", Ok(("sub-dom1.foo.com", "bar/baz/quux", Some("some-long-tag"), None)))]
    #[case::dotted_path_and_tag("b.gcr.io/test.example.com/my-app:test.example.com", Ok(("b.gcr.io", "test.example.com/my-app", Some("test.example.com"), None)))]
    #[case::snowman_punycode("xn--n3h.com/myimage:xn--n3h.com", Ok(("xn--n3h.com", "myimage", Some("xn--n3h.com"), None)))]
    #[case::whale_punycode("xn--7o8h.com/myimage:xn--7o8h.com@sha512:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff", Ok(("xn--7o8h.com", "myimage", Some("xn--7o8h.com"), Some("sha512:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"))))]
    #[case::underscored_dotted_name_with_numeric_tag("foo_bar.com:8080", Ok(("", "foo_bar.com", Some("8080"), None)))]
    #[case::underscored_path_with_numeric_tag("foo/foo_bar.com:8080", Ok(("foo", "foo_bar.com", Some("8080"), None)))]
    #[case::bare_ipv4_as_repository("192.168.1.1", Ok(("", "192.168.1.1", None, None)))]
    #[case::ipv4_as_repository_with_tag("192.168.1.1:tag", Ok(("", "192.168.1.1", Some("tag"), None)))]
    #[case::ipv4_as_repository_with_numeric_tag("192.168.1.1:5000", Ok(("", "192.168.1.1", Some("5000"), None)))]
    #[case::ipv4_as_registry("192.168.1.1/repo", Ok(("192.168.1.1", "repo", None, None)))]
    #[case::ipv4_registry_with_port("192.168.1.1:5000/repo", Ok(("192.168.1.1:5000", "repo", None, None)))]
    #[case::ipv4_registry_with_port_and_numeric_tag("192.168.1.1:5000/repo:5050", Ok(("192.168.1.1:5000", "repo", Some("5050"), None)))]
    #[case::ipv6_without_path("[2001:db8::1]", Err(ParseError::ReferenceInvalidFormat))]
    #[case::ipv6_with_port_but_no_path(
        "[2001:db8::1]:5000",
        Err(ParseError::ReferenceInvalidFormat)
    )]
    #[case::ipv6_with_tag_but_no_path("[2001:db8::1]:tag", Err(ParseError::ReferenceInvalidFormat))]
    #[case::compressed_ipv6_as_registry("[2001:db8::1]/repo", Ok(("[2001:db8::1]", "repo", None, None)))]
    #[case::expanded_ipv6_with_tag("[2001:db8:1:2:3:4:5:6]/repo:tag", Ok(("[2001:db8:1:2:3:4:5:6]", "repo", Some("tag"), None)))]
    #[case::ipv6_with_port("[2001:db8::1]:5000/repo", Ok(("[2001:db8::1]:5000", "repo", None, None)))]
    #[case::ipv6_with_port_and_tag("[2001:db8::1]:5000/repo:tag", Ok(("[2001:db8::1]:5000", "repo", Some("tag"), None)))]
    #[case::ipv6_with_port_and_digest("[2001:db8::1]:5000/repo@sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff", Ok(("[2001:db8::1]:5000", "repo", None, Some("sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"))))]
    #[case::ipv6_with_port_tag_and_digest("[2001:db8::1]:5000/repo:tag@sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff", Ok(("[2001:db8::1]:5000", "repo", Some("tag"), Some("sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"))))]
    #[case::ipv6_with_trailing_compression("[2001:db8::]:5000/repo", Ok(("[2001:db8::]:5000", "repo", None, None)))]
    #[case::ipv6_loopback_with_port("[::1]:5000/repo", Ok(("[::1]:5000", "repo", None, None)))]
    #[case::ipv6_with_zone("[fe80::1%eth0]:5000/repo", Err(ParseError::ReferenceInvalidFormat))]
    #[case::ipv6_with_invalid_zone(
        "[fe80::1%@invalidzone]:5000/repo",
        Err(ParseError::ReferenceInvalidFormat)
    )]
    #[case::path_at_limit(&format!("example.com/{}:tag", "a".repeat(255)), Ok(("example.com", &"a".repeat(255) as &str, Some("tag"), None)))]
    fn reference_parse(#[case] input: &str, #[case] expected: Result<Parts<'_>, ParseError>) {
        match expected {
            Ok((domain, path, tag, digest)) => {
                let reference = parse_strict(input).unwrap();
                assert_eq!(reference.registry(), domain);
                assert_eq!(reference.repository(), path);
                assert_eq!(reference.tag(), tag);
                assert_eq!(reference.digest(), digest);
                assert_eq!(reference.whole(), input);
            }
            Err(error) => assert_eq!(parse_strict(input), Err(error)),
        }
    }

    // TestDomainAndPath: https://github.com/distribution/reference/blob/v0.6.0/reference_test.go
    #[rstest]
    #[case::dotted_domain("test.com/foo", "test.com", "foo")]
    #[case::underscore_forces_path("test_com/foo", "", "test_com/foo")]
    #[case::single_label_domain_with_port("test:8080/foo", "test:8080", "foo")]
    #[case::dotted_domain_with_port("test.com:8080/foo", "test.com:8080", "foo")]
    #[case::hyphenated_domain_with_port("test-com:8080/foo", "test-com:8080", "foo")]
    #[case::punycode_domain_with_port("xn--n3h.com:18080/foo", "xn--n3h.com:18080", "foo")]
    fn domain_and_path(#[case] input: &str, #[case] domain: &str, #[case] path: &str) {
        let reference = parse_strict(input).unwrap();
        assert_eq!(reference.registry(), domain);
        assert_eq!(reference.repository(), path);
        assert_eq!(reference.tag(), None);
        assert_eq!(reference.digest(), None);
        assert_eq!(reference.whole(), input);
    }
}
