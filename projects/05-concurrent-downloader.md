# Project: Concurrent File Downloader

**Target Phase:** Week 4+

Async downloader with bounded concurrency, retries with backoff, progress bars, and checksum verification.

## Milestones

- [ ] Limit in-flight requests using a `Semaphore`
- [ ] Retry transient 5xx/network failures
- [ ] Verify SHA-256 digests after download
- [ ] Print structured summary report
