# NetPulse

A lightweight network diagnostic command-line tool written in Rust.

## Features
- Check whether a host responds to an HTTP request.
- Show response status and elapsed time.
- Resolve a domain name using the system DNS resolver.
- Export a simple JSON report.

## Requirements
- Rust stable (install via https://rustup.rs)

## Run
```bash
cargo run -- https://example.com
```

Save a JSON report:
```bash
cargo run -- https://example.com --json report.json
```

## Notes
NetPulse sends a normal HTTP GET request to the URL you provide. Only test systems you own or are authorized to check.

## License
MIT
