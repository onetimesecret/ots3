# Cognito Architecture

## Overview

Cognito is built as a modular Rust workspace with three main crates:

1. **cognito-core**: Core functionality (graph, vector, crypto, storage)
2. **cognito-llm**: Local LLM integration for embeddings
3. **cognito-cli**: Command-line interface

## Core Architecture

### Graph Database Layer

The graph database is built on SQLite for maximum portability and zero-configuration deployment.

**Schema:**

```sql
-- Nodes represent entities in the knowledge graph
CREATE TABLE nodes (
    id TEXT PRIMARY KEY,
    node_type TEXT NOT NULL,        -- Note, Concept, Person, etc.
    label TEXT NOT NULL,
    properties TEXT NOT NULL,        -- JSON metadata
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- Edges represent relationships
CREATE TABLE edges (
    id TEXT PRIMARY KEY,
    source TEXT NOT NULL,
    target TEXT NOT NULL,
    edge_type TEXT NOT NULL,        -- References, Contains, etc.
    weight REAL NOT NULL,
    properties TEXT NOT NULL,
    created_at TEXT NOT NULL,
    FOREIGN KEY (source) REFERENCES nodes(id),
    FOREIGN KEY (target) REFERENCES nodes(id)
);
```

**Node Types:**
- `Note`: User-created notes
- `Concept`: Extracted concepts and ideas
- `Person`: People mentioned in notes
- `Place`: Locations
- `Date`: Temporal references
- `Project`: Projects and initiatives
- `Tag`: Manual tags
- `Custom`: Extensible for custom types

**Edge Types:**
- `References`: A links to B
- `Contains`: A contains B
- `RelatedTo`: Semantic relationship
- `TemporallyNear`: Created/updated at similar times
- `Contradicts`: Opposing viewpoints
- `Supports`: Supporting evidence
- `DerivedFrom`: B was derived from A

### Vector Store

The vector store enables semantic similarity search using embeddings.

**Implementation:**
- Embeddings stored as BLOBs in SQLite
- Cosine similarity for ranking
- In-memory caching for hot vectors
- Future: FAISS integration for larger datasets

**Embedding Process:**
1. Text input → Tokenization
2. Tokenization → Model forward pass
3. Model output → L2 normalization
4. Normalized vector → Storage

**Search Process:**
1. Query → Embedding
2. Embedding → Cosine similarity with all stored vectors
3. Sort by similarity
4. Return top-k results

### Encryption Layer

**ChaCha20-Poly1305 AEAD:**
- 256-bit keys
- 96-bit nonces (random per encryption)
- Authenticated encryption (tamper-proof)

**Key Derivation:**
- Argon2id for password-based keys
- Configurable memory and iteration parameters
- Random salt per key derivation

**Data Flow:**
```
Plaintext → Encrypt → [Nonce | Ciphertext | Tag] → Storage
Storage → [Nonce | Ciphertext | Tag] → Decrypt → Plaintext
```

### Content Storage

Full-text search powered by SQLite FTS5.

**Features:**
- Trigram tokenization for partial matches
- Ranked results (BM25 algorithm)
- Phrase search
- Boolean operators

**Triggers:**
- Automatic FTS index updates on INSERT/UPDATE/DELETE
- Maintains consistency between notes and search index

## LLM Integration

### Phase 1: Deterministic Embeddings

For Phase 1, we use deterministic hash-based embeddings that:
- Don't require model downloads
- Provide consistent results
- Enable basic semantic similarity
- Are fast to compute

**Algorithm:**
```rust
1. Split text into words
2. For each word:
   a. Hash word → 64-bit integer
   b. Distribute hash across embedding dimensions
   c. Weight by 1/sqrt(word_count)
3. L2 normalize final vector
```

### Phase 2: Transformer Models

Phase 2 will integrate real transformer models:
- **sentence-transformers** compatible models
- **Candle** for inference (pure Rust)
- Quantization for efficiency
- Model caching

**Supported Models:**
- all-MiniLM-L6-v2 (384d, fast)
- all-mpnet-base-v2 (768d, accurate)
- multilingual-MiniLM (384d, multilingual)

## Entity Extraction

### Phase 1: Pattern-Based

Current implementation uses regex patterns:
- Date extraction: `YYYY-MM-DD` format
- URL detection
- Capitalized words as potential entities
- Stop word filtering

### Phase 2: NER Models

Future implementation:
- Local NER models (spaCy, Flair)
- Custom entity types
- Confidence scoring
- Coreference resolution

## Privacy Architecture

### Zero-Knowledge Principles

1. **Local Processing Only**
   - All computation on user's machine
   - No network calls for core functionality
   - Optional P2P sync (end-to-end encrypted)

2. **Encryption at Rest**
   - User-controlled keys
   - No key escrow
   - Plausible deniability

3. **No Telemetry**
   - No analytics
   - No crash reporting
   - No usage tracking

4. **Open Source**
   - Auditable code
   - Reproducible builds
   - Community security reviews

## Performance Considerations

### Graph Queries

**Optimization Strategies:**
- Indexed lookups (O(log n))
- Prepared statements (SQL compilation cached)
- Connection pooling
- Read-only transactions for queries

**Scalability:**
- Tested up to 100k nodes
- Linear performance degradation
- Future: Graph partitioning for 1M+ nodes

### Vector Search

**Current Implementation:**
- Brute-force similarity (O(n))
- Acceptable for < 10k vectors
- Cached normalization

**Future Optimizations:**
- FAISS integration (O(log n))
- Approximate nearest neighbors
- GPU acceleration (CUDA/Metal)

### Disk I/O

**Strategies:**
- SQLite WAL mode (write-ahead logging)
- Batch writes
- Connection reuse
- Memory-mapped files

## Extensibility

### Plugin System (Phase 3)

**Architecture:**
```rust
trait CognitoPlugin {
    fn name(&self) -> &str;
    fn on_note_created(&self, note: &Note) -> Result<()>;
    fn on_search(&self, query: &str) -> Result<Vec<SearchResult>>;
    fn process_content(&self, content: &str) -> Result<String>;
}
```

**Use Cases:**
- Custom entity extractors
- Domain-specific analyzers
- Export formats
- External integrations

### API Server (Phase 3)

**REST API:**
```
POST   /api/notes          Create note
GET    /api/notes          List notes
GET    /api/notes/:id      Get note
PUT    /api/notes/:id      Update note
DELETE /api/notes/:id      Delete note
POST   /api/search         Search notes
GET    /api/graph          Get graph data
GET    /api/stats          Get statistics
```

**WebSocket:**
- Real-time updates
- Graph visualization
- Collaborative editing (future)

## Future Directions

### Multi-Modal Support

- **Audio Notes**: Whisper integration for transcription
- **Images**: OCR + visual embeddings (CLIP)
- **PDFs**: Text extraction + structure analysis
- **Code**: Language-aware parsing

### Collaborative Features

- **CRDTs**: Conflict-free replicated data types
- **P2P Sync**: libp2p for peer discovery
- **Selective Sharing**: Share specific notes/graphs
- **Access Control**: Fine-grained permissions

### Visualization

- **3D Graph**: WebGPU force-directed layout
- **Timeline View**: Temporal organization
- **Heatmaps**: Concept frequency over time
- **Network Analysis**: Clustering, centrality

## Technical Decisions

### Why Rust?

- Memory safety without garbage collection
- Zero-cost abstractions
- Excellent concurrency primitives
- Growing ecosystem

### Why SQLite?

- Zero configuration
- Single-file databases
- ACID transactions
- Excellent FTS5 support
- Portable across platforms

### Why Local-First?

- Privacy by design
- Works offline
- Fast (no network latency)
- User owns their data
- No vendor lock-in

### Why Not X?

**Why not PostgreSQL?**
- Too heavy for local-first
- Requires server setup
- Overkill for single-user

**Why not Neo4j?**
- JVM dependency
- Resource intensive
- Complex deployment

**Why not cloud-based embeddings?**
- Privacy concerns
- Network dependency
- Latency
- Cost

## Conclusion

Cognito's architecture prioritizes:
1. **Privacy**: Local-first, encrypted, zero-knowledge
2. **Performance**: Efficient data structures, lazy loading
3. **Portability**: SQLite, single binary
4. **Extensibility**: Plugin system, clean APIs
5. **Simplicity**: Minimal dependencies, clear code

This foundation enables building a powerful knowledge management system while respecting user privacy and maintaining high performance.
