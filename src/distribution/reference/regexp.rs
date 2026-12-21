//! Patterns ported from [`distribution/reference` v0.6.0](https://github.com/distribution/reference/blob/v0.6.0/regexp.go).

use regex::{Regex, RegexBuilder};
use std::sync::OnceLock;

const ALPHANUMERIC: &str = r"[a-z0-9]+";
const SEPARATOR: &str = r"(?:[._]|__|[-]+)";
const DOMAIN_NAME_COMPONENT: &str = r"(?:[a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9-]*[a-zA-Z0-9])";
const OPTIONAL_PORT: &str = r"(?::[0-9]+)?";
const TAG: &str = r"[\w][\w.-]{0,127}";
// The reference grammar is narrower than the generic grammar in go-digest.
const DIGEST_PAT: &str = r"[A-Za-z][A-Za-z0-9]*(?:[-_+.][A-Za-z][A-Za-z0-9]*)*[:][[:xdigit:]]{32,}";
const IDENTIFIER: &str = r"([a-f0-9]{64})";
const IPV6_ADDRESS: &str = r"\[(?:[a-fA-F0-9:]+)\]";

fn optional(s: &str) -> String {
    format!("(?:{s})?")
}

fn any_times(s: &str) -> String {
    format!("(?:{s})*")
}

fn capture(s: &str) -> String {
    format!("({s})")
}

fn anchored(s: &str) -> String {
    format!("^{s}$")
}

fn compile(pattern: &str) -> Regex {
    // Go's \w is ASCII even if another dependency enables Unicode support in regex.
    RegexBuilder::new(pattern).unicode(false).build().unwrap()
}

fn domain_name() -> String {
    DOMAIN_NAME_COMPONENT.to_owned() + &any_times(&format!(r"\.{DOMAIN_NAME_COMPONENT}"))
}

fn host() -> String {
    format!("(?:{}|{IPV6_ADDRESS})", domain_name())
}

fn domain_and_port() -> String {
    host() + OPTIONAL_PORT
}

fn path_component() -> String {
    ALPHANUMERIC.to_owned() + &any_times(&format!("{SEPARATOR}{ALPHANUMERIC}"))
}

fn remote_name() -> String {
    let component = path_component();
    let more = any_times(&format!("/{component}"));
    component + &more
}

fn name_pat() -> String {
    optional(&(domain_and_port() + "/")) + &remote_name()
}

/// The name expression captures the domain (if present) and the path.
pub(super) fn anchored_name_regexp() -> &'static Regex {
    static REGEXP: OnceLock<Regex> = OnceLock::new();
    REGEXP.get_or_init(|| {
        let domain = optional(&(capture(&domain_and_port()) + "/"));
        compile(&anchored(&(domain + &capture(&remote_name()))))
    })
}

fn reference_pat() -> String {
    anchored(
        &(capture(&name_pat())
            + &optional(&format!(":{}", capture(TAG)))
            + &optional(&format!("@{}", capture(DIGEST_PAT)))),
    )
}

/// The reference expression captures the name, tag and digest, in that order.
pub(super) fn reference_regexp() -> &'static Regex {
    static REGEXP: OnceLock<Regex> = OnceLock::new();
    REGEXP.get_or_init(|| compile(&reference_pat()))
}

pub(super) fn anchored_identifier_regexp() -> &'static Regex {
    static REGEXP: OnceLock<Regex> = OnceLock::new();
    REGEXP.get_or_init(|| compile(&anchored(IDENTIFIER)))
}

#[cfg(test)]
mod tests;
