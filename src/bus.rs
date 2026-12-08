// SPDX-License-Identifier: BUSL-1.1
// Copyright 2024-2026 Michael Pozhidaev <msp@luwrain.org>

//! Message bus runtime model.
//!
//! This is the initial, partial implementation of a bus. The shared-memory
//! ring buffer, process-shared `pthread_rwlock`, and futex notification are
//! intentionally left unimplemented for now. The public API is shaped so
//! that those internals can be added without changing callers.

use std::fmt;

use crate::config::BusConfig;

/// Monotonically increasing message sequence number.
pub type SequenceNumber = u64;

/// A message bus created by the service.
pub struct Bus
{
    name: String,
    message_len_limit: usize,
    max_messages: usize,
    segment_name: String,
}

/// Reader-private cursor into a bus.
///
/// The cursor belongs to the reader and is never stored in shared memory.
pub struct Reader
{
    bus_name: String,
    cursor: SequenceNumber,
}

/// A message read from a bus.
pub struct Message
{
    sequence: SequenceNumber,
    data: Vec<u8>,
}

/// Error returned by bus operations.
#[derive(Debug)]
pub enum BusError
{
    /// Bus name is empty or consists only of whitespace.
    InvalidName(String),
    /// Configured message length limit is zero.
    InvalidMessageLengthLimit(usize),
    /// Configured maximum number of messages is zero.
    InvalidMaxMessages(usize),
    /// Published message is longer than the configured limit.
    MessageTooLong
    {
        /// Configured limit in bytes.
        limit: usize,
        /// Actual submitted message length in bytes.
        actual: usize,
    },
    /// The operation is planned but not implemented yet.
    NotImplemented(&'static str),
}

impl fmt::Display for BusError
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
    {
        match self
        {
            BusError::InvalidName(name) => write!(f, "invalid bus name: '{}'", name),
            BusError::InvalidMessageLengthLimit(value) =>
                write!(f, "invalid message length limit: {}", value),
            BusError::InvalidMaxMessages(value) =>
                write!(f, "invalid max messages: {}", value),
            BusError::MessageTooLong { limit, actual } =>
                write!(f, "message of {} bytes exceeds limit of {} bytes", actual, limit),
            BusError::NotImplemented(feature) =>
                write!(f, "{} is not implemented yet", feature),
        }
    }
}

impl std::error::Error for BusError
{
}

impl Bus
{
    /// Creates a bus from the given configuration.
    ///
    /// The current implementation only validates the configuration and
    /// derives the shared-memory segment name. It does not allocate or map
    /// the segment yet.
    pub fn new(config: &BusConfig) -> Result<Self, BusError>
    {
        if config.name.trim().is_empty()
        {
            return Err(BusError::InvalidName(config.name.clone()));
        }

        if config.message_len_limit == 0
        {
            return Err(BusError::InvalidMessageLengthLimit(config.message_len_limit));
        }

        if config.max_messages == 0
        {
            return Err(BusError::InvalidMaxMessages(config.max_messages));
        }

        let segment_name = format!("guidecraft_bus_{}", config.name);

        Ok(Self
        {
            name: config.name.clone(),
            message_len_limit: config.message_len_limit,
            max_messages: config.max_messages,
            segment_name,
        })
    }

    /// Returns the bus name.
    pub fn name(&self) -> &str
    {
        &self.name
    }

    /// Returns the configured message length limit in bytes.
    pub fn message_len_limit(&self) -> usize
    {
        self.message_len_limit
    }

    /// Returns the configured maximum number of messages in the ring buffer.
    pub fn max_messages(&self) -> usize
    {
        self.max_messages
    }

    /// Returns the shared-memory segment name used by this bus.
    pub fn segment_name(&self) -> &str
    {
        &self.segment_name
    }

    /// Creates a new reader with its cursor positioned before the first message.
    pub fn reader(&self) -> Reader
    {
        Reader
        {
            bus_name: self.name.clone(),
            cursor: 0,
        }
    }

    /// Publishes a message to the bus.
    ///
    /// Oversized messages are rejected. The actual shared-memory write is
    /// not implemented yet.
    pub fn publish(&self, data: &[u8]) -> Result<SequenceNumber, BusError>
    {
        if data.len() > self.message_len_limit
        {
            return Err(BusError::MessageTooLong
            {
                limit: self.message_len_limit,
                actual: data.len(),
            });
        }

        Err(BusError::NotImplemented("publish"))
    }
}

impl Reader
{
    /// Returns the name of the bus this reader is attached to.
    pub fn bus_name(&self) -> &str
    {
        &self.bus_name
    }

    /// Returns the current read cursor.
    pub fn cursor(&self) -> SequenceNumber
    {
        self.cursor
    }

    /// Reads the next unread message, if one is available.
    ///
    /// Reading from shared memory is not implemented yet.
    pub fn read_next(&mut self) -> Result<Option<Message>, BusError>
    {
        Err(BusError::NotImplemented("read_next"))
    }
}

impl Message
{
    /// Returns the sequence number of this message.
    pub fn sequence(&self) -> SequenceNumber
    {
        self.sequence
    }

    /// Returns the message payload.
    pub fn data(&self) -> &[u8]
    {
        &self.data
    }
}

#[cfg(test)]
mod tests
{
    use super::*;
    use crate::config::BusConfig;

    fn sample_config() -> BusConfig
    {
        BusConfig
        {
            name: "events".to_string(),
            message_len_limit: 1024,
            max_messages: 64,
        }
    }

    #[test]
    fn creates_bus_from_valid_config()
    {
        let bus = Bus::new(&sample_config()).unwrap();

        assert_eq!(bus.name(), "events");
        assert_eq!(bus.message_len_limit(), 1024);
        assert_eq!(bus.max_messages(), 64);
        assert_eq!(bus.segment_name(), "guidecraft_bus_events");
    }

    #[test]
    fn rejects_empty_name()
    {
        let mut config = sample_config();
        config.name = String::new();

        assert!(Bus::new(&config).is_err());
    }

    #[test]
    fn rejects_zero_message_len_limit()
    {
        let mut config = sample_config();
        config.message_len_limit = 0;

        assert!(Bus::new(&config).is_err());
    }

    #[test]
    fn rejects_zero_max_messages()
    {
        let mut config = sample_config();
        config.max_messages = 0;

        assert!(Bus::new(&config).is_err());
    }

    #[test]
    fn rejects_oversized_message()
    {
        let bus = Bus::new(&sample_config()).unwrap();
        let result = bus.publish(&vec![0u8; 1025]);

        assert!(matches!(result, Err(BusError::MessageTooLong { .. })));
    }
}

