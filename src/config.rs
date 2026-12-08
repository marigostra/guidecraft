// SPDX-License-Identifier: BUSL-1.1
// Copyright 2024-2026 Michael Pozhidaev <msp@luwrain.org>

//! Service configuration loading and data structures.
//!
//! The first version reads a very simple line-based text format without any
//! external dependencies. This keeps the project easy to build while the
//! remaining shared-memory layout details are still being defined.

use std::fmt;
use std::fs;
use std::path::Path;

/// Configuration of a single message bus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BusConfig
{
    /// Bus name used to identify the bus in the registry.
    pub name: String,
    /// Maximum allowed message length in bytes.
    pub message_len_limit: usize,
    /// Maximum number of messages stored in the bus ring buffer.
    pub max_messages: usize,
}

/// Configuration of the bus registry shared-memory segment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryConfig
{
    /// Name of the registry shared-memory segment.
    pub segment_name: String,
}

/// Top-level service configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceConfig
{
    /// Buses managed by the service.
    pub buses: Vec<BusConfig>,
    /// Registry configuration.
    pub registry: RegistryConfig,
}

/// Error returned when configuration cannot be loaded or parsed.
#[derive(Debug)]
pub enum ConfigError
{
    /// Underlying file system error.
    Io(std::io::Error),
    /// Configuration file contains invalid data.
    Parse(String),
}

impl fmt::Display for ConfigError
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
    {
        match self
        {
            ConfigError::Io(err) => write!(f, "io error: {}", err),
            ConfigError::Parse(message) => write!(f, "parse error: {}", message),
        }
    }
}

impl std::error::Error for ConfigError
{
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)>
    {
        match self
        {
            ConfigError::Io(err) => Some(err),
            ConfigError::Parse(_) => None,
        }
    }
}

impl From<std::io::Error> for ConfigError
{
    fn from(err: std::io::Error) -> Self
    {
        ConfigError::Io(err)
    }
}

impl Default for RegistryConfig
{
    fn default() -> Self
    {
        Self
        {
            segment_name: "guidecraft_registry".to_string(),
        }
    }
}

impl Default for ServiceConfig
{
    fn default() -> Self
    {
        Self
        {
            buses: Vec::new(),
            registry: RegistryConfig::default(),
        }
    }
}

impl ServiceConfig
{
    /// Reads and parses the configuration from the given file path.
    pub fn load(path: &Path) -> Result<Self, ConfigError>
    {
        let content = fs::read_to_string(path)?;
        Self::parse(&content)
    }

    /// Parses the configuration from the given text.
    ///
    /// Empty lines and lines starting with `#` are ignored. Every other line
    /// must use one of the following forms:
    ///
    /// bus <name> <message_len_limit> <max_messages>
    /// registry <segment_name>
    pub fn parse(content: &str) -> Result<Self, ConfigError>
    {
        let mut buses = Vec::new();
        let mut registry: Option<RegistryConfig> = None;

        for (index, raw_line) in content.lines().enumerate()
        {
            let line_number = index + 1;
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#')
            {
                continue;
            }

            let fields: Vec<&str> = line.split_whitespace().collect();
            match fields[0]
            {
                "bus" =>
                {
                    if fields.len() != 4
                    {
                        return Err(ConfigError::Parse(format!(
                            "line {}: expected 'bus <name> <message_len_limit> <max_messages>'",
                            line_number
                        )));
                    }

                    let message_len_limit = fields[2].parse::<usize>().map_err(|_| {
                        ConfigError::Parse(format!(
                            "line {}: invalid message_len_limit '{}'",
                            line_number, fields[2]
                        ))
                    })?;

                    let max_messages = fields[3].parse::<usize>().map_err(|_| {
                        ConfigError::Parse(format!(
                            "line {}: invalid max_messages '{}'",
                            line_number, fields[3]
                        ))
                    })?;

                    buses.push(BusConfig
                    {
                        name: fields[1].to_string(),
                        message_len_limit,
                        max_messages,
                    });
                }
                "registry" =>
                {
                    if fields.len() != 2
                    {
                        return Err(ConfigError::Parse(format!(
                            "line {}: expected 'registry <segment_name>'",
                            line_number
                        )));
                    }

                    if registry.is_some()
                    {
                        return Err(ConfigError::Parse(format!(
                            "line {}: registry is defined more than once",
                            line_number
                        )));
                    }

                    registry = Some(RegistryConfig
                    {
                        segment_name: fields[1].to_string(),
                    });
                }
                other =>
                {
                    return Err(ConfigError::Parse(format!(
                        "line {}: unknown directive '{}'",
                        line_number, other
                    )));
                }
            }
        }

        Ok(ServiceConfig
        {
            buses,
            registry: registry.unwrap_or_default(),
        })
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn parses_buses_and_registry()
    {
        let config = ServiceConfig::parse(
            "# comment\nbus events 1024 64\nregistry guidecraft_registry\nbus audio 8192 16\n",
        )
        .unwrap();

        assert_eq!(config.buses.len(), 2);

        assert_eq!(config.buses[0].name, "events");
        assert_eq!(config.buses[0].message_len_limit, 1024);
        assert_eq!(config.buses[0].max_messages, 64);

        assert_eq!(config.buses[1].name, "audio");
        assert_eq!(config.buses[1].message_len_limit, 8192);
        assert_eq!(config.buses[1].max_messages, 16);

        assert_eq!(config.registry.segment_name, "guidecraft_registry");
    }

    #[test]
    fn uses_default_registry_when_not_specified()
    {
        let config = ServiceConfig::parse("bus events 1024 64\n").unwrap();

        assert_eq!(config.buses.len(), 1);
        assert_eq!(config.registry.segment_name, "guidecraft_registry");
    }

    #[test]
    fn rejects_unknown_directive()
    {
        let result = ServiceConfig::parse("topic foo\n");

        assert!(result.is_err());
    }

    #[test]
    fn rejects_invalid_numbers()
    {
        let result = ServiceConfig::parse("bus events nope 64\n");

        assert!(result.is_err());
    }

    #[test]
    fn rejects_duplicate_registry()
    {
        let result = ServiceConfig::parse(
            "registry first\nregistry second\n",
        );

        assert!(result.is_err());
    }
}

