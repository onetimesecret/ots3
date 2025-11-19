# Cognito: A Privacy-First Personal Knowledge Graph

> **Build a local-first, AI-powered personal knowledge management system that treats your thoughts as first-class citizens.**

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org/)

## 🎯 Vision

Unlike existing note-taking tools that force hierarchical organization or rely on cloud processing, Cognito creates an intelligent, evolving knowledge graph that runs entirely on your hardware while understanding context, relationships, and meaning.

### The Problem We Solve

Current note-taking systems fail in three critical ways:

- **Search is broken:** Finding that brilliant insight from six months ago requires remembering exact keywords
- **Context dies in isolation:** Notes become digital graveyards where ideas go to be forgotten
- **Privacy is an afterthought:** Your most intimate thoughts processed on corporate servers

### Our Solution

Cognito provides:

- ✅ **Local-First Architecture:** All processing happens on your machine
- ✅ **Semantic Understanding:** AI-powered semantic search and relationship detection
- ✅ **Privacy by Design:** ChaCha20-Poly1305 encryption, no telemetry, no cloud dependencies
- ✅ **Intelligent Connections:** Automatic entity extraction and knowledge graph building
- ✅ **Zero-Knowledge Sync:** Optional P2P sync with end-to-end encryption

## 🚀 Quick Start

### Installation

```bash
# Clone the repository
git clone https://github.com/onetimesecret/ots3.git
cd ots3

# Build the project
cargo build --release

# Run Cognito
./target/release/cognito --help
```

### Basic Usage

```bash
# Initialize your knowledge graph
cognito init

# Create your first note
cognito new

# Import existing markdown files
cognito import ~/Documents/notes --pattern "*.md"

# Search semantically
cognito search "machine learning concepts" --mode semantic

# View statistics
cognito stats

# Explore the knowledge graph
cognito graph
```

## 🏗️ Architecture

### Core Components

```
cognito/
├── cognito-core/      # Core library with graph, vector, crypto modules
├── cognito-llm/       # Local LLM integration for embeddings
└── cognito-cli/       # Command-line interface
```

#### Cognito Core

**Graph Database** (`cognito-core/src/graph/`)
- SQLite-based graph storage
- Nodes: Notes, Concepts, People, Places, Projects
- Edges: References, Contains, RelatedTo, TemporallyNear
- Efficient traversal and relationship queries

**Vector Store** (`cognito-core/src/vector/`)
- Semantic similarity search using embeddings
- Cosine similarity for ranking results
- 384-dimensional vectors (compatible with sentence-transformers)

**Encryption** (`cognito-core/src/crypto/`)
- ChaCha20-Poly1305 AEAD encryption
- Argon2 key derivation from passwords
- Automatic key zeroization on drop

**Entity Extraction** (`cognito-core/src/entity/`)
- Pattern-based entity recognition (Phase 1)
- Automatic concept detection
- Future: Advanced NER with local LLMs

#### Cognito LLM

**Embedding Generation**
- Compatible with sentence-transformers models
- Deterministic embeddings for Phase 1 (no model download required)
- Phase 2: Real transformer model integration using Candle

**Supported Models:**
- all-MiniLM-L6-v2 (384 dims, fast)
- all-mpnet-base-v2 (768 dims, accurate)
- paraphrase-multilingual-MiniLM-L12-v2 (384 dims, multilingual)

## 📊 Features

### Phase 1 (Current)

✅ **Foundation**
- [x] SQLite-based graph database
- [x] Vector storage and similarity search
- [x] ChaCha20-Poly1305 encryption
- [x] Full-text search with FTS5
- [x] Entity extraction (pattern-based)
- [x] CLI interface
- [x] Markdown import/export

### Phase 2 (Planned)

🔄 **Intelligence Layer**
- [ ] Local LLM integration (Llama 3.2, Phi-3)
- [ ] Advanced entity extraction with NER
- [ ] Relationship inference engine
- [ ] Automatic summarization
- [ ] Multi-modal support (audio notes, images)

### Phase 3 (Future)

🌟 **Advanced Features**
- [ ] WebGPU-based 3D visualization
- [ ] CRDT-based P2P sync
- [ ] Plugin system
- [ ] API server with web UI
- [ ] Mobile applications

## 🔒 Privacy & Security

### Privacy Guarantees

```toml
[privacy]
telemetry = false           # No analytics ever
crash_reports = false       # No crash reporting
model_downloads = "local_cache_only"
sync_protocol = "p2p_encrypted"
```

### Security Features

- **Encryption at Rest:** All data encrypted with ChaCha20-Poly1305
- **No Cloud Dependencies:** 100% local processing
- **Memory Safety:** Written in Rust for buffer overflow protection
- **Secure Key Derivation:** Argon2 for password-based encryption
- **Zero-Knowledge Architecture:** Your data never leaves your machine

## 🛠️ Development

### Prerequisites

- Rust 1.75 or later
- SQLite 3.35+
- (Optional) CUDA/Metal for GPU acceleration

### Building from Source

```bash
# Development build
cargo build

# Run tests
cargo test

# Run with logging
RUST_LOG=debug cargo run -- stats

# Release build with optimizations
cargo build --release
```

### Project Structure

```
.
├── Cargo.toml              # Workspace configuration
├── cognito-core/
│   ├── src/
│   │   ├── lib.rs          # Main library
│   │   ├── graph/          # Graph database
│   │   ├── vector/         # Vector store
│   │   ├── crypto/         # Encryption
│   │   ├── storage/        # Content storage
│   │   └── entity/         # Entity extraction
│   └── Cargo.toml
├── cognito-llm/
│   ├── src/
│   │   ├── lib.rs          # LLM engine
│   │   ├── embeddings.rs   # Embedding generation
│   │   └── models.rs       # Model metadata
│   └── Cargo.toml
└── cognito-cli/
    ├── src/
    │   ├── main.rs         # CLI entry point
    │   └── commands/       # Command implementations
    └── Cargo.toml
```

## 📖 Documentation

### CLI Commands

#### Initialize

```bash
cognito init [--encrypt true]
```

Initialize a new knowledge graph in the current directory.

#### Create Notes

```bash
# Interactive creation
cognito new

# With title
cognito new --title "My Note"

# From file
cognito new --file ~/document.md
```

#### Search

```bash
# Full-text search
cognito search "keyword" --mode text

# Semantic search
cognito search "concept description" --mode semantic

# Hybrid search (default)
cognito search "query" --mode hybrid --limit 10
```

#### List & Show

```bash
# List all notes
cognito list

# List limited number
cognito list --limit 20

# Show specific note
cognito show <note-id>
cognito show "search term"
```

#### Import

```bash
# Import directory
cognito import ~/notes --pattern "*.md"

# Import single file
cognito import ~/document.md
```

#### Statistics

```bash
cognito stats
```

Shows:
- Total notes
- Graph nodes and edges
- Average connections per node
- Privacy settings
- Storage size

## 🤝 Contributing

We welcome contributions! Please see our [Contributing Guide](CONTRIBUTING.md) for details.

### Areas for Contribution

- **Core Features:** Implement Phase 2/3 features
- **Documentation:** Improve guides and examples
- **Testing:** Add more test coverage
- **Performance:** Optimize graph queries and vector search
- **Integrations:** Add support for more note formats

## 📜 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- Inspired by personal knowledge management systems like Obsidian, Logseq, and Roam
- Built on the shoulders of giants: Rust, SQLite, sentence-transformers
- Privacy-first philosophy influenced by projects like Syncthing and Signal

## 📬 Contact

- **Issues:** [GitHub Issues](https://github.com/onetimesecret/ots3/issues)
- **Discussions:** [GitHub Discussions](https://github.com/onetimesecret/ots3/discussions)

---

**Note:** Cognito is in active development. Phase 1 features are functional, while Phase 2/3 features are planned. We appreciate your patience and contributions as we build the future of privacy-first knowledge management.
