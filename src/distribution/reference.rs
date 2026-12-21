//! Parsing of image references such as `registry.example:5000/org/app:v1@sha256:…`.
//!
//! The specs only define parts of a reference: the repository name and tag in the
//! [distribution-spec] and the digest in the [image-spec]. The full format, the registry
//! host and the Docker Hub defaults follow the Go implementation used by Docker and
//! containerd. Parsing matches these versions:
//!
//! - [distribution/reference] `v0.6.0`,
//! - [go-digest] `v1.0.0`, which distribution/reference uses,
//! - distribution-spec and image-spec `v1.1.1`.
//!
//! [distribution-spec]: https://github.com/opencontainers/distribution-spec/blob/v1.1.1/spec.md#pulling-manifests
//! [image-spec]: https://github.com/opencontainers/image-spec/blob/v1.1.1/descriptor.md#digests
//! [distribution/reference]: https://github.com/distribution/reference/tree/v0.6.0
//! [go-digest]: https://github.com/opencontainers/go-digest/tree/v1.0.0

use std::convert::TryFrom;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

mod digest;
mod normalize;
mod regexp;

#[cfg(test)]
mod tests;

/// NAME_TOTAL_LENGTH_MAX is the maximum total number of characters in a repository name.
const NAME_TOTAL_LENGTH_MAX: usize = 255;

const DEFAULT_TAG: &str = "latest";

/// Reasons that parsing a string as a Reference can fail.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParseError {
    /// Will be returned if digest is ill-formed
    #[error("invalid checksum digest format")]
    DigestInvalidFormat,
    /// Will be returned if digest does not have a correct length
    #[error("invalid checksum digest length")]
    DigestInvalidLength,
    /// Will be returned for an unknown digest algorithm
    #[error("unsupported digest algorithm")]
    DigestUnsupported,
    /// Will be returned for an uppercase character in repository name
    #[error("repository name must be lowercase")]
    NameContainsUppercase,
    /// Will be returned if a name is empty
    #[error("repository name must have at least one component")]
    NameEmpty,
    /// Will be returned if a name is too long
    #[error("repository name must not be more than {NAME_TOTAL_LENGTH_MAX} characters")]
    NameTooLong,
    /// Will be returned if a reference is ill-formed
    #[error("invalid reference format")]
    ReferenceInvalidFormat,
    /// Will be returned if a tag is ill-formed
    #[error("invalid tag format")]
    TagInvalidFormat,
}

/// Reference provides a general type to represent any way of referencing images within an OCI registry.
///
/// # Examples
///
/// Parsing a tagged image reference:
///
/// ```
/// use oci_spec::distribution::Reference;
///
/// let reference: Reference = "docker.io/library/hello-world:latest".parse().unwrap();
///
/// assert_eq!("docker.io/library/hello-world:latest", reference.whole().as_str());
/// assert_eq!("docker.io", reference.registry());
/// assert_eq!("library/hello-world", reference.repository());
/// assert_eq!(Some("latest"), reference.tag());
/// assert_eq!(None, reference.digest());
/// ```
#[derive(Clone, Hash, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Reference {
    registry: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    mirror_registry: Option<String>,
    repository: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    digest: Option<String>,
}

impl Reference {
    /// Create a Reference with a registry, repository and tag.
    pub fn with_tag(registry: String, repository: String, tag: String) -> Self {
        Self {
            registry,
            mirror_registry: None,
            repository,
            tag: Some(tag),
            digest: None,
        }
    }

    /// Create a Reference with a registry, repository and digest.
    pub fn with_digest(registry: String, repository: String, digest: String) -> Self {
        Self {
            registry,
            mirror_registry: None,
            repository,
            tag: None,
            digest: Some(digest),
        }
    }

    /// Create a new instance of [`Reference`] with a registry, repository, tag and digest.
    ///
    /// This is useful when you need to reference an image by both its semantic version (tag)
    /// and its content-addressable digest for immutability.
    ///
    /// # Examples
    ///
    /// ```
    /// use oci_spec::distribution::Reference;
    ///
    /// let reference = Reference::with_tag_and_digest(
    ///     "docker.io".to_string(),
    ///     "library/nginx".to_string(),
    ///     "1.21".to_string(),
    ///     "sha256:abc123...".to_string(),
    /// );
    /// ```
    pub fn with_tag_and_digest(
        registry: String,
        repository: String,
        tag: String,
        digest: String,
    ) -> Self {
        Self {
            registry,
            mirror_registry: None,
            repository,
            tag: Some(tag),
            digest: Some(digest),
        }
    }

    /// Clone the Reference for the same image with a new digest.
    pub fn clone_with_digest(&self, digest: String) -> Self {
        Self {
            registry: self.registry.clone(),
            mirror_registry: self.mirror_registry.clone(),
            repository: self.repository.clone(),
            tag: None,
            digest: Some(digest),
        }
    }

    /// Set a pull mirror registry for this reference.
    ///
    /// The mirror registry will be used to resolve the image, the original registry
    /// is available via the [`Reference::namespace`] function.
    ///
    /// The original registry will be sent with the `ns` query parameter to the mirror registry.
    /// The `ns` query parameter is currently not part of the stable OCI Distribution Spec yet,
    /// but is being discussed to be added and is already used by some other implementations
    /// (for example containerd). So be aware that this feature might not work with all registries.
    ///
    /// Since this is not part of the stable OCI Distribution Spec yet, this feature is exempt from
    /// semver backwards compatibility guarantees and might change in the future.
    #[doc(hidden)]
    pub fn set_mirror_registry(&mut self, registry: String) {
        self.mirror_registry = Some(registry);
    }

    /// Resolve the registry address of a given `Reference`.
    ///
    /// Some registries, such as docker.io, uses a different address for the actual
    /// registry. This function implements such redirection.
    ///
    /// If a mirror registry is set, it will be used instead of the original registry.
    ///
    /// Like [`Reference::registry`], this returns an empty string if the reference has
    /// no registry.
    pub fn resolve_registry(&self) -> &str {
        match (self.registry(), self.mirror_registry.as_deref()) {
            (_, Some(mirror_registry)) => mirror_registry,
            ("docker.io", None) => "index.docker.io",
            (registry, None) => registry,
        }
    }

    /// Returns the name of the registry.
    ///
    /// This is empty if the first component of the name looks like a host (it contains
    /// a `.`) but is not a valid one, for example in `my_registry.local/app`.
    /// As in distribution/reference (Go), the whole name is then the repository.
    pub fn registry(&self) -> &str {
        &self.registry
    }

    /// Returns the name of the repository.
    pub fn repository(&self) -> &str {
        &self.repository
    }

    /// Returns the object's tag, if present.
    pub fn tag(&self) -> Option<&str> {
        self.tag.as_deref()
    }

    /// Returns the object's digest, if present.
    pub fn digest(&self) -> Option<&str> {
        self.digest.as_deref()
    }

    /// Returns the original registry when pulled via a mirror.
    ///
    /// Since this is not part of the stable OCI Distribution Spec yet, this feature is exempt from
    /// semver backwards compatibility guarantees and might change in the future.
    #[doc(hidden)]
    pub fn namespace(&self) -> Option<&str> {
        if self.mirror_registry.is_some() {
            Some(self.registry())
        } else {
            None
        }
    }

    /// Returns the whole reference.
    pub fn whole(&self) -> String {
        self.to_string()
    }
}

impl fmt::Display for Reference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut not_empty = false;
        if !self.registry().is_empty() {
            write!(f, "{}", self.registry())?;
            not_empty = true;
        }
        if !self.repository().is_empty() {
            if not_empty {
                write!(f, "/")?;
            }
            write!(f, "{}", self.repository())?;
            not_empty = true;
        }
        if let Some(t) = self.tag() {
            if not_empty {
                write!(f, ":")?;
            }
            write!(f, "{t}")?;
            not_empty = true;
        }
        if let Some(d) = self.digest() {
            if not_empty {
                write!(f, "@")?;
            }
            write!(f, "{d}")?;
        }
        Ok(())
    }
}

impl FromStr for Reference {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Reference::try_from(s)
    }
}

impl TryFrom<&str> for Reference {
    type Error = ParseError;

    /// Parses a reference like [`ParseNormalizedNamed`] from distribution/reference (Go):
    /// Docker Hub names get the `docker.io` domain and, for single-component names, the
    /// `library/` prefix. Unlike Go, the tag is also set to `latest` when there is no
    /// tag and no digest.
    ///
    /// Earlier versions resolved `Foo/bar` to Docker Hub. It now resolves to `Foo`.
    /// A host-like prefix that is valid only as a path, such as `my_registry.local`,
    /// now stays in the repository instead of being returned as the registry.
    /// In that case, [`Reference::registry`] and [`Reference::resolve_registry`]
    /// return an empty string. A mirror, if set, still overrides resolution.
    ///
    /// Tags must use ASCII characters. A bare 64-character lowercase hex name
    /// is an image identifier, not a repository name. Encoded values for the
    /// supported digest algorithms must use lowercase hex. Uppercase repository
    /// names can now return [`ParseError::NameContainsUppercase`] instead of
    /// [`ParseError::ReferenceInvalidFormat`].
    ///
    /// [`ParseNormalizedNamed`]: https://github.com/distribution/reference/blob/v0.6.0/normalize.go#L56
    fn try_from(s: &str) -> Result<Self, Self::Error> {
        if s.is_empty() {
            return Err(ParseError::NameEmpty);
        }
        // The identifier pattern matches exactly 64 lowercase hex characters.
        // Check the original input so that a bare image ID is rejected, but the
        // same string with a tag or registry can still be a repository name.
        // https://github.com/distribution/reference/blob/v0.6.0/normalize.go#L57
        if regexp::anchored_identifier_regexp().is_match(s) {
            return Err(ParseError::ReferenceInvalidFormat);
        }
        let mut reference = parse_strict(&normalize::normalize(s)?)?;
        if reference.tag.is_none() && reference.digest.is_none() {
            reference.tag = Some(DEFAULT_TAG.to_owned());
        }
        Ok(reference)
    }
}

impl TryFrom<String> for Reference {
    type Error = ParseError;
    fn try_from(string: String) -> Result<Self, Self::Error> {
        TryFrom::try_from(string.as_str())
    }
}

impl From<Reference> for String {
    fn from(reference: Reference) -> Self {
        reference.whole()
    }
}

/// Parses a reference like [`Parse`] in distribution/reference, without normalization.
///
/// [`Parse`]: https://github.com/distribution/reference/blob/v0.6.0/reference.go#L186
fn parse_strict(s: &str) -> Result<Reference, ParseError> {
    let pattern = regexp::reference_regexp();
    let Some(captures) = pattern.captures(s) else {
        return Err(if s.is_empty() {
            ParseError::NameEmpty
        } else if normalize::has_uppercase(s) && pattern.is_match(&s.to_ascii_lowercase()) {
            ParseError::NameContainsUppercase
        } else {
            ParseError::ReferenceInvalidFormat
        });
    };
    let name = captures.get(1).unwrap().as_str();
    let tag = captures.get(2).map(|m| m.as_str());
    let digest = captures.get(3).map(|m| m.as_str());

    let parts = regexp::anchored_name_regexp()
        .captures(name)
        .expect("a name captured by the reference pattern must match the name pattern");
    let registry = parts.get(1).map_or("", |m| m.as_str());
    let repository = parts.get(2).unwrap().as_str();
    if repository.len() > NAME_TOTAL_LENGTH_MAX {
        return Err(ParseError::NameTooLong);
    }
    if let Some(digest) = digest {
        digest::validate(digest)?;
    }

    Ok(Reference {
        registry: registry.to_owned(),
        mirror_registry: None,
        repository: repository.to_owned(),
        tag: tag.map(str::to_owned),
        digest: digest.map(str::to_owned),
    })
}
