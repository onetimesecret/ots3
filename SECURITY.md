# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

We take security seriously. If you discover a security vulnerability, please follow these steps:

### Disclosure Process

1. **Do not** open a public issue
2. Send an encrypted email to: security@personal-knowledge-graph.dev
3. Use our age public key for encryption:
   ```
   Note: Replace this with your actual age public key before deployment.
   Generate one with: age-keygen -o age-key.txt
   ```
4. Include:
   - Description of the vulnerability
   - Steps to reproduce
   - Potential impact
   - Suggested fix (if any)

### Response Timeline

- **Initial Response**: Within 48 hours
- **Status Update**: Within 7 days
- **Fix Timeline**: 90 days for disclosure

### What to Expect

1. We'll acknowledge receipt of your report
2. We'll investigate and validate the issue
3. We'll develop and test a fix
4. We'll release a patch
5. We'll publicly disclose the vulnerability (after 90 days or fix release)

### Bug Bounty

Currently, we do not offer a bug bounty program. However, we will publicly credit researchers who responsibly disclose vulnerabilities.

## Security Best Practices

### For Users

- **Keep Updated**: Always use the latest version
- **Encrypted Storage**: Store your vault in an encrypted folder (APFS, BitLocker)
- **Verify Downloads**: Check signatures on releases
- **Review Permissions**: Understand what the app can access
- **Local Only**: The app should never make unexpected network requests

### For Developers

- **No Secrets in Code**: Never commit secrets, keys, or credentials
- **Input Validation**: Validate all user input
- **SQL Injection**: Use parameterized queries only
- **Path Traversal**: Validate file paths
- **XSS Protection**: Sanitize HTML in web clipper
- **Dependency Audit**: Regular `cargo audit` and `pnpm audit`

## Known Security Considerations

### Tauri Security

The app uses Tauri's security features:
- CSP (Content Security Policy) enabled
- Limited API surface via allowlist
- File system access scoped to app data directory
- No dynamic code execution

### SQLite Security

- No user-provided SQL queries
- All queries use parameterized statements
- Database file permissions restricted to user

### Web Clipper

- Only listens on localhost (127.0.0.1)
- CORS enabled for browser extensions
- Input validation on all endpoints
- No authentication (localhost-only assumption)

**Note**: The web clipper endpoint is a potential local attack vector. Only run when actively using the browser extension.

## Threat Model

### In Scope

- Local privilege escalation
- Data exfiltration via malicious input
- Path traversal attacks
- SQL injection
- XSS in rendered content
- Memory safety issues

### Out of Scope

- Physical access to unlocked device
- Social engineering
- Denial of service (local app)
- Browser extension vulnerabilities (separate repo)

## Security Features

### Current

- ✅ Offline-first architecture
- ✅ No telemetry by default
- ✅ Tauri security isolation
- ✅ Signed updates (planned)
- ✅ Content Security Policy
- ✅ Parameterized SQL queries

### Planned

- 🔄 Vault encryption at rest
- 🔄 Signed release artifacts
- 🔄 Security audit
- 🔄 Fuzzing for parsers
- 🔄 Memory safety audit

## Dependencies

We regularly audit dependencies:

```bash
# Rust dependencies
cargo audit

# Node dependencies
pnpm audit
```

Critical vulnerabilities are patched immediately.

## Update Mechanism

- Updates distributed via GitHub Releases
- Signatures verified using minisign (planned)
- User controls update installation
- No auto-update without consent

## Privacy & Security

This project prioritizes user privacy:
- No data collection
- No analytics
- No crash reporting (unless opted in)
- No network requests (except localhost clipper)
- All processing happens locally

## Contact

**Security Email:** security@personal-knowledge-graph.dev (encrypted only)

**Age Public Key:** Replace with your actual age public key (generate with `age-keygen`)

**PGP Key:** Optional - Add your PGP key fingerprint if you prefer PGP encryption

---

**Note for Maintainers:** Before deploying to production, replace all placeholder contact information in this file with your actual security contact details. Generate encryption keys and test the disclosure process.

---

Thank you for helping keep Personal Knowledge Graph secure!
