# Contributing to Cognito

Thank you for your interest in contributing to Cognito! This document provides guidelines and information for contributors.

## Code of Conduct

We are committed to providing a welcoming and inspiring community for all. Please be respectful and constructive in your interactions.

## How to Contribute

### Reporting Bugs

1. Check if the bug has already been reported in [Issues](https://github.com/onetimesecret/ots3/issues)
2. If not, create a new issue with:
   - Clear title and description
   - Steps to reproduce
   - Expected vs actual behavior
   - Your environment (OS, Rust version, etc.)
   - Relevant logs or screenshots

### Suggesting Features

1. Check [Discussions](https://github.com/onetimesecret/ots3/discussions) for similar ideas
2. Create a new discussion describing:
   - The problem you're trying to solve
   - Your proposed solution
   - Alternative solutions you've considered
   - How it aligns with Cognito's privacy-first philosophy

### Pull Requests

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes
4. Add tests for new functionality
5. Ensure all tests pass (`cargo test`)
6. Run `cargo fmt` and `cargo clippy`
7. Commit your changes (`git commit -m 'Add amazing feature'`)
8. Push to your branch (`git push origin feature/amazing-feature`)
9. Open a Pull Request

## Development Setup

### Prerequisites

- Rust 1.75 or later
- SQLite 3.35+
- Git

### Building

```bash
# Clone your fork
git clone https://github.com/YOUR_USERNAME/ots3.git
cd ots3

# Build
cargo build

# Run tests
cargo test

# Run with debug logging
RUST_LOG=debug cargo run -- stats
```

### Project Structure

```
ots3/
├── cognito-core/       # Core library
│   ├── src/
│   │   ├── graph/      # Graph database
│   │   ├── vector/     # Vector store
│   │   ├── crypto/     # Encryption
│   │   ├── storage/    # Content storage
│   │   └── entity/     # Entity extraction
│   └── Cargo.toml
├── cognito-llm/        # LLM integration
│   ├── src/
│   │   ├── embeddings.rs
│   │   └── models.rs
│   └── Cargo.toml
├── cognito-cli/        # CLI application
│   ├── src/
│   │   ├── main.rs
│   │   └── commands/
│   └── Cargo.toml
└── docs/               # Documentation
```

## Coding Standards

### Rust Style

- Follow the [Rust Style Guide](https://doc.rust-lang.org/1.0.0/style/)
- Use `cargo fmt` before committing
- Run `cargo clippy` and address warnings
- Prefer explicit over implicit
- Document public APIs

### Example

```rust
/// Calculate cosine similarity between two vectors
///
/// # Arguments
///
/// * `a` - First normalized vector
/// * `b` - Second normalized vector
///
/// # Returns
///
/// Similarity score in range [-1, 1]
///
/// # Example
///
/// ```
/// let similarity = cosine_similarity(&vec1, &vec2);
/// assert!(similarity >= -1.0 && similarity <= 1.0);
/// ```
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}
```

### Testing

- Write unit tests for new functionality
- Use integration tests for cross-module features
- Aim for >80% code coverage on new code
- Test edge cases and error conditions

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feature() {
        // Arrange
        let input = "test";

        // Act
        let result = my_function(input);

        // Assert
        assert_eq!(result, expected);
    }
}
```

### Error Handling

- Use `anyhow::Result` for application errors
- Use `thiserror` for library errors
- Provide context with `.context()`
- Don't use `unwrap()` or `expect()` in library code

```rust
use anyhow::{Context, Result};

fn read_config(path: &Path) -> Result<Config> {
    let contents = std::fs::read_to_string(path)
        .context(format!("Failed to read config from {}", path.display()))?;

    serde_json::from_str(&contents)
        .context("Failed to parse config JSON")
}
```

## Commit Messages

Follow [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>[optional scope]: <description>

[optional body]

[optional footer(s)]
```

**Types:**
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, etc.)
- `refactor`: Code refactoring
- `test`: Adding/updating tests
- `chore`: Maintenance tasks

**Examples:**

```
feat(graph): add temporal relationship detection

Automatically create TemporallyNear edges between notes created
within 24 hours of each other.

Closes #123
```

```
fix(crypto): prevent key leakage in error paths

Ensure encryption keys are zeroized even when errors occur during
the encryption process.
```

## Areas for Contribution

### High Priority

- **LLM Integration**: Implement real transformer models (Phase 2)
- **Performance**: Optimize vector search with FAISS
- **Testing**: Increase test coverage
- **Documentation**: Improve guides and examples

### Medium Priority

- **Entity Extraction**: Advanced NER models
- **Import/Export**: Support more formats (Obsidian, Notion, etc.)
- **Visualization**: Graph visualization tools
- **Mobile**: iOS/Android applications

### Low Priority

- **Plugins**: Plugin system architecture
- **API Server**: REST API and web UI
- **Sync**: P2P synchronization
- **Multi-modal**: Audio, image support

## Privacy Guidelines

When contributing, ensure your changes:

1. **Don't introduce telemetry**: No analytics, tracking, or usage stats
2. **Don't require cloud services**: All processing must work offline
3. **Respect encryption**: Don't bypass or weaken encryption
4. **Document privacy implications**: If your change affects privacy, document it
5. **Test privacy features**: Ensure encryption and security features work

## Review Process

1. **Automated checks**: CI runs tests, linting, and formatting
2. **Code review**: Maintainers review code quality and design
3. **Testing**: Manual testing of new features
4. **Documentation**: Ensure docs are updated
5. **Merge**: Once approved, changes are merged

## Getting Help

- **Discussions**: Ask questions in [GitHub Discussions](https://github.com/onetimesecret/ots3/discussions)
- **Discord**: Join our Discord server (coming soon)
- **Email**: Contact maintainers directly for sensitive issues

## License

By contributing, you agree that your contributions will be licensed under the MIT License.

## Recognition

Contributors are recognized in:
- README.md acknowledgments
- Release notes
- Project documentation

Thank you for helping make Cognito better! 🚀
