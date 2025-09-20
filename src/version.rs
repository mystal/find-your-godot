use std::{
    fmt::{self, Display, Formatter},
    str::FromStr,
};

use anyhow::{anyhow, bail, Context};
use serde::Deserialize;

// List of Godot versions:
// https://godotengine.org/download/archive/
// Repository with all builds:
// https://github.com/godotengine/godot-builds/
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub struct GodotVersion {
    pub major: u8,
    pub minor: u8,
    pub patch: u8,
    pub suffix: GodotVersionSuffix,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum GodotVersionSuffix {
    Alpha(u8),
    Dev(u8),
    Beta(u8),
    Rc(u8),
    Stable,
    // Custom {
    //     version_str: String,
    // },
}

impl Display for GodotVersionSuffix {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stable => write!(f, "stable"),
            Self::Alpha(v) => write!(f, "alpha{}", v),
            Self::Dev(v) => write!(f, "dev{}", v),
            Self::Beta(v) => write!(f, "beta{}", v),
            Self::Rc(v) => write!(f, "rc{}", v),
        }
    }
}

impl Display for GodotVersion {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)?;
        if self.patch > 0 {
            write!(f, ".{}", self.patch)?;
        }
        if self.suffix != GodotVersionSuffix::Stable {
            write!(f, "-{}", self.suffix)?;
        }
        Ok(())
    }
}

impl GodotVersion {
    pub fn get_full_version(&self) -> String {
        if self.patch == 0 {
            format!("{}.{}-{}", self.major, self.minor, self.suffix)
        } else {
            format!("{}.{}.{}-{}", self.major, self.minor, self.patch, self.suffix)
        }
    }

    pub fn get_short_version(&self) -> String {
        format!("{}", self)
    }
}

// Taken from:
// https://github.com/serde-rs/serde/issues/908#issuecomment-2929512791
impl<'de> Deserialize<'de> for GodotVersion {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::{de, de::Visitor};

        struct GodotVersionVisitor;

        impl<'de> Visitor<'de> for GodotVersionVisitor {
            type Value = GodotVersion;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a Godot version string")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                FromStr::from_str(v).map_err(de::Error::custom)
            }
        }

        deserializer.deserialize_str(GodotVersionVisitor)
    }
}

#[derive(Debug, PartialEq)]
pub enum GodotVersionParseError {
}

#[derive(Debug, PartialEq)]
pub enum GodotVersionSuffixParseError {
}

impl FromStr for GodotVersion {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (version, suffix) = if let Some((version, suffix)) = s.split_once('-') {
            (version, suffix)
        } else {
            (s, "stable")
        };
        // TODO: Support _mono at the end of the suffix for dotnet engine versions.

        let mut split_version = version.split('.');
        let major = split_version.next()
            .ok_or_else(|| anyhow!("Could not parse Godot version: {}", version))
            .and_then(|v| v.parse::<u8>()
                .with_context(|| format!("Could not parse major version {}", v))
            )?;
        let minor = split_version.next()
            .ok_or_else(|| anyhow!("Could not parse Godot version: {}", version))
            .and_then(|v| v.parse::<u8>()
                .with_context(|| format!("Could not parse minor version {}", v))
            )?;
        // Patch version number is optional. Default to 0 if not included.
        let patch_str = split_version.next()
            .unwrap_or("0");
        let patch = patch_str.parse()
            .with_context(|| format!("Could not parse patch version {}", patch_str))?;
        if let Some(_) = split_version.next() {
            bail!("Could not parse Godot version: {}\nFound extra dot delimiter(s).", version);
        }
        let suffix = suffix.parse()?;
        Ok(Self {
            major,
            minor,
            patch,
            suffix,
        })
    }
}

impl FromStr for GodotVersionSuffix {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "stable" {
            Ok(Self::Stable)
        } else if let Some(rest) = s.strip_prefix("alpha") {
            let version = rest.parse()
                .with_context(|| format!("Invalid alpha version number: {}", rest))?;
            Ok(Self::Alpha(version))
        } else if let Some(rest) = s.strip_prefix("dev") {
            let version = rest.parse()
                .with_context(|| format!("Invalid dev version number: {}", rest))?;
            Ok(Self::Dev(version))
        } else if let Some(rest) = s.strip_prefix("beta") {
            let version = rest.parse()
                .with_context(|| format!("Invalid beta version number: {}", rest))?;
            Ok(Self::Beta(version))
        } else if let Some(rest) = s.strip_prefix("rc") {
            let version = rest.parse()
                .with_context(|| format!("Invalid rc version number: {}", rest))?;
            Ok(Self::Rc(version))
        } else {
            bail!("Unsupported version suffix: {}", s);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_valid_versions() -> anyhow::Result<()> {
        assert_eq!(GodotVersion::from_str("4.0")?, GodotVersion {
            major: 4,
            minor: 0,
            patch: 0,
            suffix: GodotVersionSuffix::Stable,
        });
        assert_eq!(GodotVersion::from_str("4.0-stable")?, GodotVersion {
            major: 4,
            minor: 0,
            patch: 0,
            suffix: GodotVersionSuffix::Stable,
        });
        assert_eq!(GodotVersion::from_str("4.0.0-stable")?, GodotVersion {
            major: 4,
            minor: 0,
            patch: 0,
            suffix: GodotVersionSuffix::Stable,
        });
        assert_eq!(GodotVersion::from_str("4.0.1-stable")?, GodotVersion {
            major: 4,
            minor: 0,
            patch: 1,
            suffix: GodotVersionSuffix::Stable,
        });
        assert_eq!(GodotVersion::from_str("10.20.30-stable")?, GodotVersion {
            major: 10,
            minor: 20,
            patch: 30,
            suffix: GodotVersionSuffix::Stable,
        });
        Ok(())
    }

    #[test]
    fn test_parse_valid_suffixes() -> anyhow::Result<()> {
        assert_eq!(GodotVersionSuffix::from_str("stable")?, GodotVersionSuffix::Stable);
        assert_eq!(GodotVersionSuffix::from_str("alpha1")?, GodotVersionSuffix::Alpha(1));
        assert_eq!(GodotVersionSuffix::from_str("dev2")?, GodotVersionSuffix::Dev(2));
        assert_eq!(GodotVersionSuffix::from_str("beta3")?, GodotVersionSuffix::Beta(3));
        assert_eq!(GodotVersionSuffix::from_str("rc4")?, GodotVersionSuffix::Rc(4));
        Ok(())
    }

    #[test]
    fn test_version_ordering() -> anyhow::Result<()> {
        assert!(GodotVersion::from_str("4.0")? == GodotVersion::from_str("4.0")?);
        assert!(GodotVersion::from_str("4.0-beta0")? < GodotVersion::from_str("4.0-rc0")?);
        assert!(GodotVersion::from_str("4.0-rc0")? < GodotVersion::from_str("4.0-rc1")?);
        assert!(GodotVersion::from_str("4.0")? < GodotVersion::from_str("4.0.1")?);
        assert!(GodotVersion::from_str("4.0")? < GodotVersion::from_str("4.1")?);
        assert!(GodotVersion::from_str("4.0")? < GodotVersion::from_str("5.0")?);
        Ok(())
    }

    #[test]
    fn test_suffix_ordering() -> anyhow::Result<()> {
        assert!(GodotVersionSuffix::Stable == GodotVersionSuffix::Stable);
        assert!(GodotVersionSuffix::Rc(1) < GodotVersionSuffix::Stable);
        assert!(GodotVersionSuffix::Beta(1) < GodotVersionSuffix::Rc(1));
        assert!(GodotVersionSuffix::Dev(1) < GodotVersionSuffix::Beta(1));
        assert!(GodotVersionSuffix::Alpha(1) < GodotVersionSuffix::Dev(1));

        assert!(GodotVersionSuffix::Alpha(1) < GodotVersionSuffix::Alpha(2));
        assert!(GodotVersionSuffix::Dev(1) < GodotVersionSuffix::Dev(2));
        assert!(GodotVersionSuffix::Beta(1) < GodotVersionSuffix::Beta(2));
        assert!(GodotVersionSuffix::Rc(1) < GodotVersionSuffix::Rc(2));
        Ok(())
    }
}
