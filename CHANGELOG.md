# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial project structure with Tauri + SvelteKit
- SQLite database with nodes and edges tables
- Tantivy full-text search integration
- D3-force graph visualization
- Command palette (Ctrl+K)
- Note editor with save functionality
- Sidebar with search and statistics
- Web clipper endpoint (localhost:11416)
- GEXF and DOT export functionality
- ONNX NLP pipeline (placeholder)
- Auto dark/light theme support
- Keyboard-first navigation

### Changed
- N/A

### Deprecated
- N/A

### Removed
- N/A

### Fixed
- N/A

### Security
- Implemented Tauri security isolation
- Added CSP headers
- Parameterized SQL queries to prevent injection

## [0.1.0] - TBD

### Added
- Initial release
- Basic knowledge graph functionality
- Offline-first architecture
- Local NLP processing
- Multi-format import (Markdown, HTML, PDF, text)
- Visual graph with zoom/pan
- Full-text search
- Export to GEXF and DOT formats

[Unreleased]: https://github.com/yourid/personal-knowledge-graph/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/yourid/personal-knowledge-graph/releases/tag/v0.1.0
