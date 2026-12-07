//! Some simple utility functions to work with configurations.
use config::{Config, ConfigError, File, Map, Source, Value};
use std::{env, path::PathBuf};

const CONFIG_FILE: &str = "CONFIG_FILE";
const DEFAULT_CONFIG_FILE: &str = "conf/application";

#[derive(Clone, Debug)]
struct SubConfig {
    value: Map<String, Value>,
}

impl Source for SubConfig {
    fn clone_into_box(&self) -> Box<dyn Source + Send + Sync> {
        Box::new(self.clone())
    }

    fn collect(&self) -> Result<Map<String, Value>, ConfigError> {
        Ok(self.value.clone())
    }
}

/// Loads the configuration from the file returned by `config_filename`.
pub fn config() -> Result<config::Config, ConfigError> {
    config::Config::builder()
        .add_source(config::File::with_name(&config_filename()))
        .build()
}

/// The returned filename is either the value of the environment variable `CONFIG_FILE` or
/// `conf/application`.
pub fn config_filename() -> String {
    match env::var_os(CONFIG_FILE) {
        Some(v) => v
            .to_str()
            .map_or(DEFAULT_CONFIG_FILE.to_string(), |s| s.to_string()),
        None => DEFAULT_CONFIG_FILE.to_string(),
    }
}

/// Loads the configuration from `conf` and, if not present, from the default loaded by the
/// `config` function. The default is optional. So, it will not produce errors.
pub fn load_config_or_default(
    conf: Option<&PathBuf>,
) -> Result<Option<config::Config>, ConfigError> {
    Ok(if let Some(c) = conf.and_then(|c| c.to_str()) {
        Some(Config::builder().add_source(File::with_name(c)).build()?)
    } else {
        config().ok()
    })
}

/// Returns the map behind `path` as a `Config`.
pub fn sub_config(config: &Config, path: &str) -> Result<Config, ConfigError> {
    Config::builder()
        .add_source(SubConfig {
            value: config.get_table(path)?,
        })
        .build()
}
