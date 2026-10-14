use globset::{Glob, GlobSet, GlobSetBuilder};
use std::path::Path;

/// O(patterns) to build; O(patterns) per path match (globset compiled).
pub struct ExcludeMatcher {
    set: GlobSet,
}

impl ExcludeMatcher {
    pub fn from_patterns(patterns: &[String]) -> Result<Self, globset::Error> {
        let mut builder = GlobSetBuilder::new();
        for p in patterns {
            builder.add(Glob::new(p)?);
        }
        Ok(Self {
            set: builder.build()?,
        })
    }

    pub fn is_excluded(&self, relative: &Path) -> bool {
        self.set.is_match(relative)
    }
}
