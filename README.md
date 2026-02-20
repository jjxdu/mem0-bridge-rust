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

✅ **Intuitive CLI**
- Built with clap
- Supports natural flag placement: `search "query" -t contact -t person`
- Automatic help generation

✅ **Error Handling**
- Strong typing with Rust's type system
- anyhow for error context
- Graceful degradation

## Installation

```bash
cd /opt/mem0-bridge-rust
cargo build --release
cp target/release/mem0-bridge /usr/local/bin/mem0-bridge-rust
```

## Usage

### Status
```bash
mem0-bridge-rust status
```

### Add Memory
```bash
# Basic
mem0-bridge-rust add "User prefers dark mode"

# With tags
mem0-bridge-rust add "Contact info: John, Taipei" --tag contact --tag person

# Or
mem0-bridge-rust add "Contact info: John, Taipei" -t contact -t person
```

### Search
```bash
# Basic search
mem0-bridge-rust search "dark mode"

# With tag filter
mem0-bridge-rust search "John" --tag contact

# Multiple tags (AND logic)
mem0-bridge-rust search "John" -t contact -t person

# Limit results
mem0-bridge-rust search "preferences" --limit 10
```

### Tag Management
```bash
# List all tags
mem0-bridge-rust tags list

# Show statistics
mem0-bridge-rust tags stats
```

### Sync
```bash
# Sync MEMORY.md files
mem0-bridge-rust sync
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

3. **Robust Writes**
   - Auto-retry on failure
   - Exponential backoff
   - Better error messages

4. **Type Safety**
   - Compile-time guarantees
   - No runtime panics
   - Better memory safety

## Dependencies

- clap: CLI parsing
- serde/serde_json: JSON handling
- reqwest: HTTP client
- tokio: Async runtime
- anyhow/thiserror: Error handling
- chrono: Date/time
- log/env_logger: Logging

## Performance

- Binary size: ~6 MB (20% smaller than Go)
- Startup time: Fast
- Memory usage: Efficient
- Compile time: ~30 seconds

## License

MIT

## Author

JaDing - OpenClaw Memory System
