# Security Policy

## Reporting a Vulnerability

GoodAsNew reads low-level hardware interfaces (`SMBIOS`, `IOCTL`, `IOKit`, `sysfs`) and runs on machines users are considering buying or selling. We take privilege safety, memory safety, and privacy leaks seriously.

If you discover a security vulnerability (such as unsafe privilege escalation, panics on malformed EDID/SMBIOS tables, or privacy redaction bypasses):

1. **Do not** open a public issue with exploit details.
2. Use GitHub's **Private Vulnerability Reporting** ("Security" tab -> "Report a vulnerability") or contact the maintainer (`@mhdztr`) directly.
3. Include affected OS, crate/component, and reproduction steps.

We aim to acknowledge reports within 72 hours and release fixes promptly.
