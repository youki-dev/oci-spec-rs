//! Docker Hub defaults from [`distribution/reference` v0.6.0](https://github.com/distribution/reference/blob/v0.6.0/normalize.go).

use super::ParseError;

const DOCKER_HUB_DOMAIN: &str = "docker.io";
const DOCKER_HUB_DOMAIN_LEGACY: &str = "index.docker.io";
const DOCKER_HUB_OFFICIAL_REPO_NAME: &str = "library";
const LOCALHOST: &str = "localhost";

pub(super) fn normalize(name: &str) -> Result<String, ParseError> {
    let (domain, remainder) = split_docker_domain(name);
    // Go checks only up to the first colon. For a digest-only reference, this
    // includes the algorithm, but not the encoded value.
    let remote = remainder.split(':').next().unwrap_or_default();
    if has_uppercase(remote) {
        return Err(ParseError::NameContainsUppercase);
    }
    if domain == DOCKER_HUB_DOMAIN && !remainder.contains('/') {
        Ok(format!(
            "{domain}/{DOCKER_HUB_OFFICIAL_REPO_NAME}/{remainder}"
        ))
    } else {
        Ok(format!("{domain}/{remainder}"))
    }
}

/// Selects a domain without checking its syntax. The strict parser can still
/// interpret the whole name as a path if the selected domain is not a valid host.
fn split_docker_domain(name: &str) -> (&str, &str) {
    match name.split_once('/') {
        Some((DOCKER_HUB_DOMAIN_LEGACY, rest)) => (DOCKER_HUB_DOMAIN, rest),
        Some((domain, rest)) if is_domain_candidate(domain) => (domain, rest),
        _ => (DOCKER_HUB_DOMAIN, name),
    }
}

fn is_domain_candidate(s: &str) -> bool {
    // Docker Hub names are lowercase, so an uppercase first component is a host candidate.
    s == LOCALHOST || s.contains(['.', ':']) || has_uppercase(s)
}

pub(super) fn has_uppercase(s: &str) -> bool {
    // Unlike Go's strings.ToLower, only ASCII case affects the error we report.
    s.bytes().any(|b| b.is_ascii_uppercase())
}

#[cfg(test)]
mod tests;
