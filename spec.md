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

The service owns and manages a set of message buses. Each bus is backed by its
own dedicated shared-memory segment and can be accessed concurrently by
multiple processes.

Access to the shared memory of a bus is synchronized with a pthread_rwlock
that is placed in shared memory and initialized with PTHREAD_PROCESS_SHARED
enabled.

A bus carries variable-length data. There is no partitioning inside a bus:
a bus does not contain topics, subchannels, or separate queues.

Any process may publish messages to a bus. All readers of a bus receive all
published messages. The bus follows a speed-first model and does not keep
track of its readers.

Every message carries a unique monotonically increasing sequence number.
Readers track their own cursors and therefore always know which messages they
have already read.

Readers are notified about new messages through futexes placed in shared
memory.

The service also provides a registry that lets clients obtain the list of
buses. The registry is itself a dedicated shared-memory segment protected by
the same process-shared pthread_rwlock synchronization.

## Confirmed Decisions

### Runtime and Delivery

- The component is a standalone binary, not an embedded library.
- The target operating system is Linux.
- The Rust toolchain version is 1.75.
- Maximum performance is the top priority.

### Buses

- The service manages multiple buses.
- Each bus is backed by exactly one dedicated shared-memory segment.
- Buses are created only by the service.
- A bus stores variable-length messages.
- A bus has no internal partitioning.
- Any process may publish messages to a bus.
- All readers of a bus receive all published messages.
- A bus does not keep track of its readers.
- Readers track their own read cursors.
- Reader cursors are stored in reader-private memory, not in shared memory.
- Every message has a unique monotonically increasing sequence number.
- The fast path of a bus is a ring buffer.
- The bus follows a speed-first model.
- A separate slow long-term history store is planned; lagging readers may
  fetch missed messages from that history.
- The concrete design of the long-term history store is not defined yet.

### Bus Configuration

- The service configuration defines a message length limit for a bus.
- The service configuration defines the maximum number of messages stored in
  a bus.

### Publishing Semantics

- A message whose length exceeds the configured limit is rejected.
- The publishing client is responsible for not submitting an oversized
  message.
- When the ring buffer is full, the oldest message is overwritten.
- Publishing never blocks to wait for free space.
- Clients are expected to be well-behaved and cooperative.
- The service does not protect a bus from clients that violate data
  integrity.

### Shared Memory and Synchronization

- Shared-memory access is synchronized with pthread_rwlock.
- The pthread_rwlock is stored in shared memory.
- The pthread_rwlock is initialized with PTHREAD_PROCESS_SHARED enabled.

### Notifications

- Readers are notified about new messages with futexes.
- The futexes are stored in shared memory.

### Registry

- The service exposes an interface that lets clients retrieve the list of
  buses.
- The bus registry is stored in a dedicated shared-memory segment.
- The registry segment is protected by the same process-shared
  pthread_rwlock synchronization as a bus.
- The registry segment is configured in the service configuration.
- The list of buses is defined in the service configuration.
- Dynamic changes to the bus list are not supported in the first version.

## Functional Requirements

The requirements below are based only on the details confirmed so far.

- The service shall manage a set of buses.
- Each bus shall be backed by its own dedicated shared-memory segment.
- Only the service shall create buses.
- Each bus shall store variable-length data.
- All access to a bus shared-memory region shall be synchronized with a
  process-shared pthread_rwlock.
- Any process shall be able to publish messages to a bus.
- All readers of a bus shall receive all published messages.
- A bus shall not keep track of its readers.
- Readers shall track their own read cursors.
- Reader cursors shall be stored in reader-private memory.
- Every message shall carry a unique monotonically increasing sequence
  number.
- Readers shall be able to determine, from their cursor, which messages they
  have already read.
- A bus shall use a ring buffer as its fast path.
- The service shall provide a slow long-term history store so that lagging
  readers can retrieve messages they missed.
- Readers shall be notified about new messages with futexes stored in shared
  memory.
- The service shall provide clients with a way to obtain the current list of
  buses.
- The bus registry shall be stored in a dedicated shared-memory segment.
- The bus registry shall be protected by a process-shared pthread_rwlock.
- The registry segment and the bus list shall be taken from the service
  configuration.
- Dynamic changes to the bus list shall not be supported in the first
  version.
- Each bus shall enforce the configured message length limit.
- A message whose length exceeds the configured limit shall be rejected.
- Each bus shall store no more than the configured maximum number of
  messages.
- When a bus ring buffer is full, publishing shall overwrite the oldest
  message.
- Publishing shall not block while waiting for free space.
- The service shall not protect a bus from clients that violate data
  integrity.

## Performance Requirements

- The implementation shall be optimized for maximum throughput.
- The implementation shall minimize per-message overhead.
- The bus fast path shall prioritize speed.
- Shared-memory synchronization shall use process-shared pthread_rwlock
  primitives.
- Futex-based notification shall be used for new-message signaling.

## Open Design Questions

The following topics still need to be decided and will be added to this
specification once clarified.

- The exact in-memory layout of a bus and its ring-buffer slots.
- Whether the sequence number is stored inside each ring-buffer slot or
  tracked separately.
- How the long-term history store is addressed and how readers fetch missed
  messages from it.
- How a dead process that holds the pthread_rwlock is handled.
- What metrics and logging the service exposes.

