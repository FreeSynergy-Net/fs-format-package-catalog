//! Pattern: Value Object – the bounds of one catalog read. Every count and every text of the file is held to one of them;
//! the node limit, the DOCTYPE refusal and the depth of unknown parts are those of the `AppStream` reader for foreign data.

/// The bounds of one read; [`CatalogLimits::default`] holds the values below.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogLimits {
    bytes: usize,
    components: usize,
    releases: usize,
    artifacts: usize,
    custom_values: usize,
    text_bytes: usize,
}

impl Default for CatalogLimits {
    fn default() -> Self {
        Self {
            bytes: Self::DEFAULT_MAX_BYTES,
            components: Self::DEFAULT_MAX_COMPONENTS,
            releases: Self::DEFAULT_MAX_RELEASES,
            artifacts: Self::DEFAULT_MAX_ARTIFACTS,
            custom_values: Self::DEFAULT_MAX_CUSTOM_VALUES,
            text_bytes: Self::DEFAULT_MAX_TEXT_BYTES,
        }
    }
}

impl CatalogLimits {
    /// The largest file read (our catalog is about 0.1 MiB). Above the ceiling of the `AppStream` reader a read is refused.
    pub const DEFAULT_MAX_BYTES: usize = 8 * 1024 * 1024;
    /// The most components (offers) of one file.
    pub const DEFAULT_MAX_COMPONENTS: usize = 4096;
    /// The most releases of one offer.
    pub const DEFAULT_MAX_RELEASES: usize = 256;
    /// The most artifacts of one release.
    pub const DEFAULT_MAX_ARTIFACTS: usize = 64;
    /// The most `<custom>` values of one offer.
    pub const DEFAULT_MAX_CUSTOM_VALUES: usize = 256;
    /// The longest single text as written (markup of a description included), in bytes.
    pub const DEFAULT_MAX_TEXT_BYTES: usize = 16 * 1024;

    /// The largest file read, in bytes.
    #[must_use]
    pub const fn max_bytes(&self) -> usize {
        self.bytes
    }

    /// The most components of one file.
    #[must_use]
    pub const fn max_components(&self) -> usize {
        self.components
    }

    /// The most releases of one offer.
    #[must_use]
    pub const fn max_releases(&self) -> usize {
        self.releases
    }

    /// The most artifacts of one release.
    #[must_use]
    pub const fn max_artifacts(&self) -> usize {
        self.artifacts
    }

    /// The most `<custom>` values of one offer.
    #[must_use]
    pub const fn max_custom_values(&self) -> usize {
        self.custom_values
    }

    /// The longest single text, in bytes.
    #[must_use]
    pub const fn max_text_bytes(&self) -> usize {
        self.text_bytes
    }

    /// With another file size limit.
    #[must_use]
    pub const fn with_max_bytes(mut self, max: usize) -> Self {
        self.bytes = max;
        self
    }

    /// With another component limit.
    #[must_use]
    pub const fn with_max_components(mut self, max: usize) -> Self {
        self.components = max;
        self
    }

    /// With another release limit.
    #[must_use]
    pub const fn with_max_releases(mut self, max: usize) -> Self {
        self.releases = max;
        self
    }

    /// With another artifact limit.
    #[must_use]
    pub const fn with_max_artifacts(mut self, max: usize) -> Self {
        self.artifacts = max;
        self
    }

    /// With another custom value limit.
    #[must_use]
    pub const fn with_max_custom_values(mut self, max: usize) -> Self {
        self.custom_values = max;
        self
    }

    /// With another text limit.
    #[must_use]
    pub const fn with_max_text_bytes(mut self, max: usize) -> Self {
        self.text_bytes = max;
        self
    }
}
