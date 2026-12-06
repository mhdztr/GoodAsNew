# PRIVACY.md — Offline Guarantee & Redaction Policy

## 1. Zero-Network, Zero-Telemetry Guarantee

When inspecting a stranger's laptop at a meetup or auditing inventory for resale, **trust is everything**:
- **100% Offline Execution:** GoodAsNew makes **zero** outbound network connections at runtime. No analytics, no crash-reporting endpoints, no remote font CDNs, no silent update pings.
- **Zero Persistent Footprint (Portable Mode):** Running GoodAsNew does not install background services, scheduled tasks, or hidden registry keys. Files are only written to disk when the user explicitly triggers an Export.
- **Verifiable Open Source:** All probing and scoring code is MIT-licensed and inspectable in `crates/`.

---

## 2. Privacy Shield (Default-ON Redaction)

By default, screenshots, Listing Cards (PNG), and exported reports **redact** personally identifiable or license-sensitive fields before rendering or writing:

| Field | Redacted Form (Default) | Revealed Form (User Opt-In) |
| :--- | :--- | :--- |
| Chassis / Board Serial Number | `••••-••••-A4F2` (last 4 chars or masked) | Full serial |
| Drive Serial Number | `••••-901C` | Full drive serial |
| MAC Addresses | `XX:XX:XX:XX:4E:12` | Full MAC |
| System Hostname / Username | `[Redacted Host]` | Actual hostname |
| OS Product Key / License ID | `•••••-•••••-•••••-7X9Q` | Partial/full key where applicable |

Toggling Privacy Shield off in the UI clearly marks exports as **UNREDACTED** so sellers never accidentally post a serial number to Marketplace or Reddit.
