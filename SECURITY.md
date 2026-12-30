# Security Policy

## Supported versions

| Version | Supported |
| --- | --- |
| `1.0.0-beta.1` | Yes |
| `< 1.0.0-beta.1` | No |

## Reporting a vulnerability

Please do **not** open a public GitHub issue for a security vulnerability.

Use **GitHub Private Vulnerability Reporting** on this repository:
1. Open the **Security** tab of `Saketh-Chandra/Aside`.
2. Choose **Report a vulnerability**.
3. Include a clear description, affected version and OS, reproduction steps, and potential impact.

We acknowledge reports promptly and coordinate a fix before public disclosure.

## Security model notes

- Aside runs locally with no account and no network listener.
- The public `aside` CLI talks only to the local Aside instance running as the same OS user. See [ADR 0023](Docs/adr/0023-public-aside-command.md).
- Character Package import validates Manifests and rejects path traversal outside the Package folder. Aside never downloads remote models on its own.
- Diagnostic logs (`diagnostic-log.txt`) stay local unless you export and share them. Review logs before posting them on public issues.
