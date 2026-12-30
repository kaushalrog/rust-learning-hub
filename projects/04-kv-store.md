# Project: Append-Only KV Store

**Target Phase:** Week 4+

Bitcask-inspired persistent key-value store with an in-memory index and log compaction.

## Milestones

- [ ] Define binary/JSON log record format
- [ ] Support `set`, `get`, `rm` commands
- [ ] Rebuild index on startup from log
- [ ] Implement compaction to reclaim stale keys
