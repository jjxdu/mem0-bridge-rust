# mem0-bridge (Rust Edition)

A robust memory bridge with Ollama + Qdrant, rewritten in Rust for better CLI experience and error handling.

## Features

✅ **Robust Writing**
- Auto-retry with exponential backoff (3 retries)
- Comprehensive error handling
- Batch write support

✅ **Tag System**
- Add tags when creating memories
- Filter search by tags
- List all tags
- Tag statistics
- Tag cleanup (remove invalid tags)

✅ **Intuitive CLI**
- Built with clap
- Supports natural flag placement: `search "query" -t contact -t person`
- Automatic help generation

✅ **Error Handling**
- Strong typing with Rust's type system
- anyhow for error context
- Graceful degradation
- Input validation

✅ **Advanced Features**
- JSON output mode (`--json`)
- Verbose mode (`--verbose`)
- Progress indicators
- Delete/Get memories by ID

## Installation

```bash
cd /opt/mem0-bridge-rust
cargo build --release
cp target/release/mem0-bridge /usr/local/bin/mem0-bridge-rust
```

## Usage

### Global Options
```bash
# Verbose output (shows progress)
mem0-bridge --verbose add "Memory"

# JSON output (for scripting)
mem0-bridge --json search "query"
```

### Status
```bash
mem0-bridge status
mem0-bridge --json status
```

### Add Memory
```bash
# Basic
mem0-bridge add "User prefers dark mode"

# With tags
mem0-bridge add "Contact info: John, Taipei" --tag contact --tag person

# Or
mem0-bridge add "Contact info: John, Taipei" -t contact -t person
```

### Search
```bash
# Basic search
mem0-bridge search "dark mode"

# With tag filter
mem0-bridge search "John" --tag contact

# Multiple tags (AND logic)
mem0-bridge search "John" -t contact -t person

# Limit results
mem0-bridge search "preferences" --limit 10

# JSON output
mem0-bridge --json search "dark mode"
```

### Tag Management
```bash
# List all tags
mem0-bridge tags list

# Show statistics
mem0-bridge tags stats

# Clean up invalid tags
mem0-bridge tags clean
```

### Memory Operations
```bash
# Get memory by ID
mem0-bridge get 1234567890

# Delete memory by ID
mem0-bridge delete 1234567890
```

### Sync
```bash
# Sync MEMORY.md files
mem0-bridge sync
```

## Configuration

Config file: `/root/.openclaw/mem0/config.json`

```json
{
  "embedding": {
    "model": "qwen3-embedding"
  },
  "llm": {
    "model": "qwen2.5:3b"
  },
  "qdrant": {
    "host": "localhost",
    "port": 6333
  },
  "user_id": "openclaw"
}
```

## Architecture

```
/opt/mem0-bridge-rust/
├── Cargo.toml
├── src/
│   ├── main.rs           # Entry point
│   ├── cli/
│   │   ├── mod.rs        # CLI definitions (clap)
│   │   └── commands.rs   # Command implementations
│   ├── clients/
│   │   ├── ollama.rs     # Ollama API client
│   │   └── qdrant.rs     # Qdrant API client
│   ├── config/
│   │   └── mod.rs        # Configuration management
│   └── models/
│       ├── mod.rs
│       └── memory.rs     # Data structures
├── tests/
│   └── integration_test.rs
└── target/
    └── release/
        └── mem0-bridge   # Compiled binary
```

## Comparison: Go vs Rust

| Feature | Go (Old) | Rust (New) |
|---------|----------|------------|
| CLI Library | flag (basic) | clap (excellent) |
| Flag Placement | ❌ Before command | ✅ Anywhere |
| Error Handling | panic/err | ✅ anyhow/thiserror |
| Type Safety | Medium | ✅ Strong |
| Binary Size | ~8 MB | ~6 MB |
| Performance | Good | Better |
| Maintenance | Medium | ✅ High |

## Key Improvements

1. **Tag Filtering Works**
   - `search "query" --tag contact` actually filters by tag
   - Multiple tags supported

2. **Better CLI**
   - Flags can be anywhere: `search -t contact "query"`
   - Auto-generated help: `--help`
   - Subcommands: `tags list`, `tags stats`
   - JSON output: `--json`
   - Verbose mode: `--verbose`

3. **Robust Writes**
   - Auto-retry on failure
   - Exponential backoff
   - Better error messages
   - Input validation

4. **Type Safety**
   - Compile-time guarantees
   - No runtime panics
   - Better memory safety

5. **New Features**
   - Delete memories by ID
   - Get memory details
   - Clean invalid tags
   - Progress indicators

## Dependencies

- clap: CLI parsing
- serde/serde_json: JSON handling
- reqwest: HTTP client
- tokio: Async runtime
- anyhow/thiserror: Error handling
- chrono: Date/time
- log/env_logger: Logging
- tempfile: Testing

## Testing

```bash
# Run unit tests
cargo test

# Run integration tests
cargo test --test integration_test

# Run with verbose output
RUST_BACKTRACE=1 cargo test
```

## Performance

- Binary size: ~6 MB (20% smaller than Go)
- Startup time: Fast
- Memory usage: Efficient
- Compile time: ~30 seconds

## License

MIT

## Author

JaDing - OpenClaw Memory System
