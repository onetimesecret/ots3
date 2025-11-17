# Contributing to Personal Knowledge Graph

Thank you for your interest in contributing! This document provides guidelines for contributing to the project.

## Code of Conduct

- Be respectful and inclusive
- Welcome newcomers and help them get started
- Focus on constructive feedback
- Respect different viewpoints and experiences

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/your-username/personal-knowledge-graph.git`
3. Create a branch: `git checkout -b feature/your-feature-name`
4. Make your changes
5. Test your changes thoroughly
6. Commit with conventional commits (see below)
7. Push to your fork
8. Open a Pull Request

## Development Setup

```bash
# Install dependencies
pnpm install
cargo fetch

# Run development server
pnpm tauri dev

# Run tests
pnpm test:unit
cargo test

# Lint and format
pnpm lint
pnpm format
cargo clippy --all-targets -- -D warnings
cargo fmt
```

## Conventional Commits

We use [Conventional Commits](https://www.conventionalcommits.org/) for commit messages:

- `feat:` New feature
- `fix:` Bug fix
- `docs:` Documentation changes
- `style:` Code style changes (formatting, etc.)
- `refactor:` Code refactoring
- `test:` Adding or updating tests
- `chore:` Maintenance tasks
- `perf:` Performance improvements

Examples:
```
feat: add vector similarity search
fix: resolve graph rendering issue on Safari
docs: update installation instructions
refactor: simplify node deduplication logic
```

## Pull Request Guidelines

### Before Submitting

- [ ] Code follows the project's coding standards
- [ ] All tests pass
- [ ] New features include tests
- [ ] Documentation is updated
- [ ] Commit messages follow conventional commits
- [ ] No new linter warnings

### PR Template

When opening a PR, please include:

**Description**
Clear description of what this PR does and why.

**Type of Change**
- [ ] Bug fix
- [ ] New feature
- [ ] Breaking change
- [ ] Documentation update

**Privacy Impact**
Does this change affect user privacy or data handling?
- [ ] Yes (explain below)
- [ ] No

**Testing**
How has this been tested?

**Screenshots** (if applicable)

**Checklist**
- [ ] I have tested this locally
- [ ] I have added tests
- [ ] I have updated documentation
- [ ] This PR is ready for review

## Code Style

### TypeScript/Svelte

- Use tabs for indentation
- Single quotes for strings
- No semicolons
- Max line length: 100 characters
- Use TypeScript strict mode
- Prefer `const` over `let`

### Rust

- Follow Rust standard style (rustfmt)
- Use clippy and address warnings
- Prefer explicit types in public APIs
- Document public functions
- Use `?` for error handling

## Architecture Guidelines

### Frontend

- Keep components small and focused
- Use Svelte stores for global state
- Avoid external dependencies when possible
- Ensure WCAG 2.2 AA accessibility
- Test keyboard navigation

### Backend

- Keep functions pure when possible
- Use explicit error types
- Avoid unwrap() in production code
- Document complex algorithms
- Minimize allocations in hot paths

## Testing

### Frontend Tests

```bash
pnpm test:unit
```

- Write tests for new components
- Test user interactions
- Test edge cases
- Use vitest for unit tests

### Backend Tests

```bash
cargo test
```

- Test database operations
- Test search functionality
- Test NLP pipeline
- Use property-based testing where appropriate

## Documentation

- Update README.md for user-facing changes
- Update inline documentation for code changes
- Add examples for new features
- Keep documentation concise and clear

## Privacy Considerations

Always consider privacy impact when making changes:

- Does this collect any data?
- Does this make network requests?
- Does this access the file system?
- Does this expose user data?

If yes to any, document it clearly and ensure user consent.

## Release Process

Maintainers handle releases:

1. Update version in `package.json` and `Cargo.toml`
2. Update CHANGELOG.md
3. Create git tag: `git tag v0.x.0`
4. Push tag: `git push origin v0.x.0`
5. GitHub Actions builds and publishes release

## Questions?

- Open a GitHub Discussion for questions
- Join our community chat (coming soon)
- Check existing issues and PRs

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
