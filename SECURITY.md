# Security policy

## Supported versions

tpt-vita is pre-release (0.1.0). Only the `main` branch receives security fixes.

## Reporting a vulnerability

Please do not open a public issue for a security problem.

Report it privately to the maintainers at **[security contact to be set by TPT Solutions]**.
Include the affected crate, the version or commit, and steps to reproduce.

We aim to acknowledge a report within 5 working days.

## Scope and known limits

- tpt-vita is research software. It is not a medical device and its results
  must not be used for clinical decisions.
- Patient data must not be committed to the repository. Fixtures are synthetic.
- Known advisories accepted in `deny.toml` are listed, with reasons, in
  `docs/LICENSING.md`.
- Proof certificates are signed with Ed25519 only when a signing key is
  supplied. Unsigned certificates carry no authenticity guarantee.
