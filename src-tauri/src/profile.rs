//! Profile and settings storage.
//!
//! Each profile has a stable `id` (= file stem, snake_case) and a free-form
//! display `name` (the `[profile].name` field inside the TOML). The id is
//! the canonical identifier used everywhere — by `settings.toml`, by the
//! frontend dropdown values, and by the Tauri commands. The name is purely
//! cosmetic and can be edited freely without breaking references.
//!
//! Layout under the app data directory:
//! ```text
//! settings.toml          # { active_profile = "rouvy" }   ← id
//! profiles/
//!   rouvy.toml
//!   zwift.toml
//!   my_whoosh.toml
//! ```

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const SETTINGS_FILE: &str = "settings.toml";
const PROFILES_DIR: &str = "profiles";

/// Path of the bundled profiles directory, relative to Tauri's `resource_dir`.
/// Mirrors the source layout under `src-tauri/` and the entry in
/// `tauri.conf.json`'s `bundle.resources` (which preserves the directory
/// structure when copying into the bundle).
const BUNDLED_PROFILES_SUBPATH: [&str; 2] = ["resources", "profiles"];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub active_profile: Option<String>,
}

/// Lightweight summary used by `list_profiles` to expose both the stable
/// `id` (file stem) and the human-readable `[profile].name` to the UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileSummary {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Profile {
    #[serde(default)]
    pub profile: ProfileMeta,
    #[serde(default)]
    pub buttons: HashMap<String, Action>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfileMeta {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
}

/// A button → keyboard action.
///
/// - `Single("up")`: a single keystroke
/// - `Toggle(["1", "6"])`: alternates between the two keys on each press;
///   first press uses index 0.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Action {
    Single(String),
    Toggle([String; 2]),
}

#[derive(Debug, thiserror::Error)]
pub enum ProfileError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("toml parse error: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("toml serialize error: {0}")]
    Serialize(#[from] toml::ser::Error),
    #[error("invalid profile id: {0:?}")]
    InvalidId(String),
}

fn validate_id(id: &str) -> Result<(), ProfileError> {
    let bad = id.is_empty()
        || id.contains('/')
        || id.contains('\\')
        || id.contains("..")
        || id.contains('\0')
        || id.starts_with('.');
    if bad {
        Err(ProfileError::InvalidId(id.to_string()))
    } else {
        Ok(())
    }
}

pub fn settings_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(SETTINGS_FILE)
}

/// Suggests a default profile id from a free-form display name (CamelCase,
/// spaces, etc.): inserts `_` before each uppercase letter that follows a
/// lowercase letter or digit, lowercases everything, and replaces whitespace
/// and hyphens with `_`. Used when creating a new profile — once written,
/// the id is stable and decoupled from any later changes to the display name.
pub fn suggest_id_from_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut prev_is_word = false;
    for c in name.chars() {
        if c.is_whitespace() || c == '-' {
            if !out.is_empty() && !out.ends_with('_') {
                out.push('_');
            }
            prev_is_word = false;
        } else if c.is_uppercase() {
            if prev_is_word {
                out.push('_');
            }
            for lc in c.to_lowercase() {
                out.push(lc);
            }
            prev_is_word = false;
        } else {
            out.push(c);
            prev_is_word = c.is_lowercase() || c.is_ascii_digit();
        }
    }
    out
}

pub fn profile_path(app_data_dir: &Path, id: &str) -> PathBuf {
    app_data_dir
        .join(PROFILES_DIR)
        .join(format!("{id}.toml"))
}

pub fn load_settings(app_data_dir: &Path) -> Result<Settings, ProfileError> {
    let path = settings_path(app_data_dir);
    let contents = std::fs::read_to_string(path)?;
    Ok(toml::from_str(&contents)?)
}

pub fn save_settings(app_data_dir: &Path, settings: &Settings) -> Result<(), ProfileError> {
    std::fs::create_dir_all(app_data_dir)?;
    let contents = toml::to_string(settings)?;
    std::fs::write(settings_path(app_data_dir), contents)?;
    Ok(())
}

pub fn load_profile(app_data_dir: &Path, id: &str) -> Result<Profile, ProfileError> {
    validate_id(id)?;
    let path = profile_path(app_data_dir, id);
    let contents = std::fs::read_to_string(path)?;
    Ok(toml::from_str(&contents)?)
}

pub fn save_profile(
    app_data_dir: &Path,
    id: &str,
    profile: &Profile,
) -> Result<(), ProfileError> {
    validate_id(id)?;
    std::fs::create_dir_all(app_data_dir.join(PROFILES_DIR))?;
    let contents = toml::to_string_pretty(profile)?;
    std::fs::write(profile_path(app_data_dir, id), contents)?;
    Ok(())
}

pub fn delete_profile(app_data_dir: &Path, id: &str) -> Result<(), ProfileError> {
    validate_id(id)?;
    std::fs::remove_file(profile_path(app_data_dir, id))?;
    Ok(())
}

/// Returns the profiles currently on disk as `(id, name)` pairs, sorted by
/// display name. The id is the file stem; the name is the `[profile].name`
/// field inside the TOML (and falls back to the id if that field is empty).
/// Returns an empty list (not an error) if the `profiles/` directory is
/// missing. Files that fail to read or parse are logged and skipped.
pub fn list_profiles(app_data_dir: &Path) -> Result<Vec<ProfileSummary>, ProfileError> {
    let profiles_dir = app_data_dir.join(PROFILES_DIR);
    let entries = match std::fs::read_dir(&profiles_dir) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(ProfileError::Io(e)),
    };
    let mut summaries = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if path.extension().and_then(|s| s.to_str()) != Some("toml") {
            continue;
        }
        let id = match path.file_stem().and_then(|s| s.to_str()) {
            Some(s) => s.to_string(),
            None => continue,
        };
        let contents = match std::fs::read_to_string(&path) {
            Ok(c) => c,
            Err(e) => {
                tracing::warn!("could not read profile {} ({e})", path.display());
                continue;
            }
        };
        let profile: Profile = match toml::from_str(&contents) {
            Ok(p) => p,
            Err(e) => {
                tracing::warn!("could not parse profile {} ({e})", path.display());
                continue;
            }
        };
        let name = if profile.profile.name.is_empty() {
            id.clone()
        } else {
            profile.profile.name
        };
        summaries.push(ProfileSummary { id, name });
    }
    summaries.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(summaries)
}

/// Loads the profile referenced by `settings.toml`'s `active_profile` field
/// (an id). Returns `None` if settings or the profile file is missing or
/// invalid.
pub fn load_active(app_data_dir: &Path) -> Option<Profile> {
    let settings = load_settings(app_data_dir).ok()?;
    let id = settings.active_profile?;
    load_profile(app_data_dir, &id).ok()
}

const DEFAULT_ACTIVE_PROFILE_ID: &str = "rouvy";

fn copy_default_profiles_from_resources(
    resources_dir: &Path,
    profiles_dir: &Path,
) -> std::io::Result<()> {
    let mut source_dir = resources_dir.to_path_buf();
    for segment in BUNDLED_PROFILES_SUBPATH {
        source_dir.push(segment);
    }
    let entries = match std::fs::read_dir(&source_dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            tracing::warn!("no bundled profiles found at {}", source_dir.display());
            return Ok(());
        }
        Err(e) => return Err(e),
    };

    for entry in entries {
        let path = entry?.path();
        if path.extension().and_then(|s| s.to_str()) != Some("toml") {
            continue;
        }
        let file_name = match path.file_name() {
            Some(name) => name,
            None => continue,
        };
        let target = profiles_dir.join(file_name);
        std::fs::copy(&path, &target)?;
        tracing::info!("seeded default profile: {}", target.display());
    }

    Ok(())
}

/// Seeds the user's `profiles/` directory the first time it is empty by
/// copying every `.toml` file from `<resources>/profiles/` verbatim, and
/// writes a `settings.toml` pointing at the default active profile if none
/// exists. Existing user files are never overwritten.
///
/// The set of bundled profiles is whatever ships in the `resources/profiles/`
/// directory at build time — nothing is hardcoded in Rust.
pub fn seed_defaults(app_data_dir: &Path, resources_dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(app_data_dir)?;
    let profiles_dir = app_data_dir.join(PROFILES_DIR);

    let is_empty = match std::fs::read_dir(&profiles_dir) {
        Ok(mut entries) => entries.next().is_none(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            std::fs::create_dir_all(&profiles_dir)?;
            true
        }
        Err(e) => return Err(e),
    };

    if !is_empty {
        return Ok(());
    }

    copy_default_profiles_from_resources(resources_dir, &profiles_dir)?;

    let s_path = settings_path(app_data_dir);
    if !s_path.exists() {
        std::fs::write(
            &s_path,
            format!("active_profile = \"{DEFAULT_ACTIVE_PROFILE_ID}\"\n"),
        )?;
        tracing::info!("seeded settings: {}", s_path.display());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Stand-in for what Tauri's `resource_dir()` returns: the parent path
    /// under which the bundle's `resources/profiles/` lives. Mirrors the
    /// `src-tauri/` layout.
    fn bundled_resources_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    fn bundled_profiles_dir() -> PathBuf {
        let mut p = bundled_resources_dir();
        for segment in BUNDLED_PROFILES_SUBPATH {
            p.push(segment);
        }
        p
    }

    #[test]
    fn parses_a_typical_profile() {
        let toml = r#"
[profile]
name = "Rouvy"
description = "Mapping pour Rouvy"

[buttons]
Up        = "up"
A         = "return"
LeftBrake = ["1", "6"]
"#;
        let profile: Profile = toml::from_str(toml).unwrap();
        assert_eq!(profile.profile.name, "Rouvy");
        match profile.buttons.get("Up") {
            Some(Action::Single(k)) => assert_eq!(k, "up"),
            other => panic!("expected Single, got {other:?}"),
        }
        match profile.buttons.get("LeftBrake") {
            Some(Action::Toggle(pair)) => assert_eq!(pair, &["1".to_string(), "6".to_string()]),
            other => panic!("expected Toggle, got {other:?}"),
        }
    }

    #[test]
    fn parses_settings() {
        let s: Settings = toml::from_str(r#"active_profile = "Zwift""#).unwrap();
        assert_eq!(s.active_profile.as_deref(), Some("Zwift"));
    }

    #[test]
    fn settings_default_when_empty() {
        let s: Settings = toml::from_str("").unwrap();
        assert!(s.active_profile.is_none());
    }

    #[test]
    fn seed_defaults_copies_every_bundled_profile() {
        let dir = tempfile::tempdir().unwrap();
        seed_defaults(dir.path(), &bundled_resources_dir()).unwrap();

        let bundled = bundled_profiles_dir();
        let mut expected_names: Vec<String> = std::fs::read_dir(&bundled)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("toml"))
            .map(|e| {
                let contents = std::fs::read_to_string(e.path()).unwrap();
                toml::from_str::<Profile>(&contents).unwrap().profile.name
            })
            .collect();
        expected_names.sort();

        assert!(!expected_names.is_empty(), "no bundled profiles found");
        let names: Vec<String> = list_profiles(dir.path())
            .unwrap()
            .into_iter()
            .map(|s| s.name)
            .collect();
        assert_eq!(names, expected_names);

        let settings = load_settings(dir.path()).unwrap();
        assert_eq!(
            settings.active_profile.as_deref(),
            Some(DEFAULT_ACTIVE_PROFILE_ID)
        );
    }

    #[test]
    fn seed_defaults_preserves_existing_profiles() {
        let dir = tempfile::tempdir().unwrap();
        let profiles_dir = dir.path().join(PROFILES_DIR);
        std::fs::create_dir_all(&profiles_dir).unwrap();
        std::fs::write(
            profiles_dir.join("custom.toml"),
            "[profile]\nname = \"Custom\"\n",
        )
        .unwrap();

        seed_defaults(dir.path(), &bundled_resources_dir()).unwrap();

        // None of the bundled profiles should have been written: the only file
        // present is still the user's "custom.toml".
        let listed = list_profiles(dir.path()).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, "custom");
        assert_eq!(listed[0].name, "Custom");
        // settings.toml should also be left alone.
        assert!(!settings_path(dir.path()).exists());
    }

    #[test]
    fn seed_defaults_is_idempotent_on_second_run() {
        let dir = tempfile::tempdir().unwrap();
        let resources = bundled_resources_dir();
        seed_defaults(dir.path(), &resources).unwrap();

        // Mutate any seeded profile; a second seed must not overwrite it.
        let any_profile = list_profiles(dir.path()).unwrap().pop().unwrap();
        let path = profile_path(dir.path(), &any_profile.id);
        let marker = format!(
            "[profile]\nname = \"{}\"\ndescription = \"tweaked\"\n",
            any_profile.name
        );
        std::fs::write(&path, &marker).unwrap();

        seed_defaults(dir.path(), &resources).unwrap();

        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            marker,
            "second seed overwrote {}",
            path.display()
        );
    }

    #[test]
    fn each_bundled_profile_is_valid_toml() {
        let dir = bundled_profiles_dir();
        let mut count = 0;
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().and_then(|s| s.to_str()) != Some("toml") {
                continue;
            }
            let contents = std::fs::read_to_string(&path).unwrap();
            let p: Profile = toml::from_str(&contents)
                .unwrap_or_else(|e| panic!("{} failed to parse: {e}", path.display()));
            assert!(
                !p.profile.name.is_empty(),
                "{} has empty [profile].name",
                path.display()
            );
            count += 1;
        }
        assert!(count > 0, "no bundled profiles found in {}", dir.display());
    }

    #[test]
    fn seed_defaults_copies_arbitrary_resources_dir() {
        let app_dir = tempfile::tempdir().unwrap();
        let resources_dir = tempfile::tempdir().unwrap();
        let mut resources_profiles_dir = resources_dir.path().to_path_buf();
        for segment in BUNDLED_PROFILES_SUBPATH {
            resources_profiles_dir.push(segment);
        }
        std::fs::create_dir_all(&resources_profiles_dir).unwrap();
        std::fs::write(
            resources_profiles_dir.join("custom.toml"),
            "[profile]\nname = \"Custom\"\n\n[buttons]\nA = \"return\"\n",
        )
        .unwrap();

        seed_defaults(app_dir.path(), resources_dir.path()).unwrap();

        let profile = load_profile(app_dir.path(), "custom").unwrap();
        assert_eq!(profile.profile.name, "Custom");
        let listed = list_profiles(app_dir.path()).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, "custom");
        assert_eq!(listed[0].name, "Custom");
    }

    #[test]
    fn suggest_id_handles_camel_snake_and_separators() {
        assert_eq!(suggest_id_from_name("Rouvy"), "rouvy");
        assert_eq!(suggest_id_from_name("Zwift"), "zwift");
        assert_eq!(suggest_id_from_name("MyWhoosh"), "my_whoosh");
        assert_eq!(suggest_id_from_name("TestProfile"), "test_profile");
        assert_eq!(suggest_id_from_name("My Profile"), "my_profile");
        assert_eq!(suggest_id_from_name("test_2"), "test_2");
        assert_eq!(suggest_id_from_name("123"), "123");
        assert_eq!(suggest_id_from_name("ABC"), "abc");
    }

    #[test]
    fn validate_id_accepts_normal_ids() {
        assert!(validate_id("rouvy").is_ok());
        assert!(validate_id("my_profile").is_ok());
        assert!(validate_id("test_2").is_ok());
        assert!(validate_id("123").is_ok());
    }

    #[test]
    fn validate_id_rejects_path_traversal_and_empty() {
        for bad in ["", "../foo", "foo/bar", "foo\\bar", ".hidden", "x\0y", ".."] {
            assert!(
                matches!(validate_id(bad), Err(ProfileError::InvalidId(_))),
                "should reject {bad:?}"
            );
        }
    }

    #[test]
    fn list_profiles_returns_sorted_summaries() {
        let dir = tempfile::tempdir().unwrap();
        let profiles_dir = dir.path().join(PROFILES_DIR);
        std::fs::create_dir_all(&profiles_dir).unwrap();
        for (file, name) in [("a.toml", "Zebra"), ("b.toml", "Apple"), ("c.toml", "Mango")] {
            std::fs::write(
                profiles_dir.join(file),
                format!("[profile]\nname = \"{name}\"\n"),
            )
            .unwrap();
        }
        let listed = list_profiles(dir.path()).unwrap();
        let pairs: Vec<(String, String)> = listed
            .into_iter()
            .map(|s| (s.id, s.name))
            .collect();
        assert_eq!(
            pairs,
            vec![
                ("b".into(), "Apple".into()),
                ("c".into(), "Mango".into()),
                ("a".into(), "Zebra".into()),
            ]
        );
    }

    #[test]
    fn list_profiles_empty_when_dir_missing() {
        let dir = tempfile::tempdir().unwrap();
        assert!(list_profiles(dir.path()).unwrap().is_empty());
    }

    #[test]
    fn list_profiles_skips_non_toml() {
        let dir = tempfile::tempdir().unwrap();
        let profiles_dir = dir.path().join(PROFILES_DIR);
        std::fs::create_dir_all(&profiles_dir).unwrap();
        std::fs::write(profiles_dir.join("foo.toml"), "[profile]\nname = \"Foo\"\n").unwrap();
        std::fs::write(profiles_dir.join("README.md"), "ignored").unwrap();
        std::fs::write(profiles_dir.join("notes.txt"), "also ignored").unwrap();
        let listed = list_profiles(dir.path()).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, "foo");
        assert_eq!(listed[0].name, "Foo");
    }

    #[test]
    fn list_profiles_falls_back_to_id_when_name_missing() {
        let dir = tempfile::tempdir().unwrap();
        let profiles_dir = dir.path().join(PROFILES_DIR);
        std::fs::create_dir_all(&profiles_dir).unwrap();
        std::fs::write(profiles_dir.join("nameless.toml"), "[buttons]\n").unwrap();
        let listed = list_profiles(dir.path()).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, "nameless");
        assert_eq!(listed[0].name, "nameless");
    }

    #[test]
    fn save_profile_round_trips_through_load_profile() {
        let dir = tempfile::tempdir().unwrap();
        let mut p = Profile::default();
        p.profile.name = "Test Display Name".into();
        p.profile.description = Some("hello".into());
        p.buttons
            .insert("Up".into(), Action::Single("up".into()));
        p.buttons.insert(
            "LeftBrake".into(),
            Action::Toggle(["1".into(), "6".into()]),
        );

        save_profile(dir.path(), "test", &p).unwrap();
        let loaded = load_profile(dir.path(), "test").unwrap();

        assert_eq!(loaded.profile.name, "Test Display Name");
        assert_eq!(loaded.profile.description.as_deref(), Some("hello"));
        assert!(matches!(loaded.buttons.get("Up"), Some(Action::Single(k)) if k == "up"));
        assert!(matches!(
            loaded.buttons.get("LeftBrake"),
            Some(Action::Toggle(pair)) if pair == &["1".to_string(), "6".to_string()]
        ));
    }

    #[test]
    fn save_profile_rejects_bad_ids_without_writing() {
        let dir = tempfile::tempdir().unwrap();
        let p = Profile::default();
        assert!(save_profile(dir.path(), "../escape", &p).is_err());
        assert!(!dir.path().join(PROFILES_DIR).exists() || list_profiles(dir.path()).unwrap().is_empty());
    }

    #[test]
    fn delete_profile_removes_the_file() {
        let dir = tempfile::tempdir().unwrap();
        save_profile(dir.path(), "tmp", &Profile::default()).unwrap();
        assert!(profile_path(dir.path(), "tmp").exists());
        delete_profile(dir.path(), "tmp").unwrap();
        assert!(!profile_path(dir.path(), "tmp").exists());
    }

    #[test]
    fn save_settings_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let s = Settings {
            active_profile: Some("zwift".into()),
        };
        save_settings(dir.path(), &s).unwrap();
        let loaded = load_settings(dir.path()).unwrap();
        assert_eq!(loaded.active_profile.as_deref(), Some("zwift"));
    }
}
