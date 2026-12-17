use crate::codec::Value;

use super::error::ConfigError;
use super::json::{encode_object, object, parse_object, read_string, read_version, take_object};
use super::store::{DEFAULT_PROFILE, safe_profile_name};

/// Reporting preferences shared by all settings and user profiles.
#[derive(Debug, Clone, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub struct ErrorReportingConfig {
    pub consent: String,
    pub consent_version: i32,
    pub user_id: String,
}

impl Default for ErrorReportingConfig {
    fn default() -> Self {
        // An ID is only needed when the host implements error reporting.
        Self {
            consent: "UNDECIDED".to_owned(),
            consent_version: 2,
            user_id: String::new(),
        }
    }
}

/// `global.json`: the two active profile selectors and installation preferences.
#[derive(Debug, Clone, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub struct GlobalConfig {
    version: i32,
    pub selected_settings_profile: String,
    pub selected_user_profile: String,
    pub error_reporting: ErrorReportingConfig,
}

impl Default for GlobalConfig {
    fn default() -> Self {
        Self {
            version: Self::VERSION,
            selected_settings_profile: DEFAULT_PROFILE.to_owned(),
            selected_user_profile: DEFAULT_PROFILE.to_owned(),
            error_reporting: ErrorReportingConfig::default(),
        }
    }
}

impl GlobalConfig {
    pub const VERSION: i32 = 1;

    pub fn version(&self) -> i32 {
        self.version
    }

    pub fn from_json(raw: &str) -> Result<Self, ConfigError> {
        let mut fields = parse_object(raw)?;
        let version = read_version(&mut fields, Self::VERSION)?;
        let mut config = Self {
            version,
            ..Self::default()
        };
        read_string(
            &mut fields,
            "selectedSettingsProfile",
            &mut config.selected_settings_profile,
        )?;
        read_string(
            &mut fields,
            "selectedUserProfile",
            &mut config.selected_user_profile,
        )?;
        if !safe_profile_name(&config.selected_settings_profile) {
            config.selected_settings_profile = DEFAULT_PROFILE.to_owned();
        }
        if !safe_profile_name(&config.selected_user_profile) {
            config.selected_user_profile = DEFAULT_PROFILE.to_owned();
        }
        let mut reporting = take_object(&mut fields, "errorReporting")?;
        read_string(
            &mut reporting,
            "consent",
            &mut config.error_reporting.consent,
        )?;
        if !matches!(
            config.error_reporting.consent.as_str(),
            "UNDECIDED" | "ALLOWED" | "DENIED"
        ) {
            return Err(ConfigError::schema("invalid error reporting consent"));
        }
        read_string(
            &mut reporting,
            "userId",
            &mut config.error_reporting.user_id,
        )?;
        if let Some(value) = reporting.remove("consentVersion") {
            config.error_reporting.consent_version = value
                .as_i32()
                .ok_or_else(|| ConfigError::schema("invalid consentVersion"))?;
        }
        Ok(config)
    }

    pub fn to_json(&self) -> String {
        let mut reporting = object([
            ("consent", self.error_reporting.consent.as_str().into()),
            (
                "consentVersion",
                self.error_reporting.consent_version.into(),
            ),
        ]);
        // The upstream server generates its own installation ID when this field is missing.
        if !self.error_reporting.user_id.is_empty() {
            reporting.insert(
                "userId".to_owned(),
                self.error_reporting.user_id.as_str().into(),
            );
        }
        encode_object(object([
            ("version", self.version.into()),
            (
                "selectedSettingsProfile",
                self.selected_settings_profile.as_str().into(),
            ),
            (
                "selectedUserProfile",
                self.selected_user_profile.as_str().into(),
            ),
            ("errorReporting", Value::Object(reporting)),
        ]))
    }
}
