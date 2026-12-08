# Bus Service Specification

## Status

Intermediate draft.

This document captures the design details that have been clarified so far.
Several design decisions are still open and are listed at the end of this
document.

## Overview

The component is a Linux service written in Rust and delivered as a standalone
binary. The Rust toolchain version is 1.75. The primary non-functional
requirement is maximum performance.

The service owns and manages a set of message buses. The set of buses is
dynamic and may change at runtime.

Each bus is backed by shared memory and can be accessed concurrently by
multiple processes. Access to the shared memory of a bus is synchronized with
a pthread_rwlock that is placed in shared memory and initialized with
PTHREAD_PROCESS_SHARED enabled.

A bus carries variable-length data. There is no partitioning inside a bus:
a bus does not contain topics, subchannels, or separate queues.

The service provides clients with an interface to obtain the current list of
buses.

## Confirmed Decisions

- The component is a standalone binary, not an embedded library.
- The target operating system is Linux.
- The Rust toolchain version is 1.75.
- Maximum performance is the top priority.
- The service manages multiple buses.
- The set of buses is dynamic and may change at runtime.
- Each bus is stored in shared memory and is accessible from multiple
  processes.
- Shared-memory access is synchronized with pthread_rwlock.
- The pthread_rwlock is stored in shared memory.
- The pthread_rwlock is initialized with PTHREAD_PROCESS_SHARED enabled.
- A bus stores variable-length messages.
- A bus has no internal partitioning.
- The service exposes an interface that lets clients retrieve the list of
  buses.

## Functional Requirements

The requirements below are based only on the details confirmed so far.

- The service shall manage a dynamic set of buses.
- The service shall allow the set of buses to change at runtime.
- Each bus shall be accessible by multiple processes through shared memory.
- Each bus shall store variable-length data.
- All access to a bus shared-memory region shall be synchronized with a
  process-shared pthread_rwlock.
- The service shall provide clients with a way to obtain the current list of
  buses.

## Performance Requirements

- The implementation shall be optimized for maximum throughput.
- The implementation shall minimize per-message overhead.
- Shared-memory synchronization shall use process-shared pthread_rwlock
  primitives.

## Open Design Questions

The following topics still need to be decided and will be added to this
specification once clarified.

- How bus shared-memory segments are created, addressed, and discovered by
  clients.
- Whether each bus uses a dedicated shared-memory segment or multiple buses
  share one segment.
- The exact in-memory layout of a bus.
- The maximum message size and the behavior when a bus is full.
- Whether a bus has one reader, multiple competing readers, or multiple
  broadcast readers.
- Whether reading removes a message or messages are overwritten later.
- How readers are notified about new data.
- How the bus list is transferred to clients and over which channel.
- What operations, besides listing buses, are available to clients.
- How a dead process that holds the pthread_rwlock is handled.
- What metrics and logging the service exposes.

