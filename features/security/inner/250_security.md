# Security & Compliance Memories (features/security, band 250–299)

## Memory #CSF_250_000:

**Title:** Trust boundaries, cryptographic signing, and non-overridable admin controls

**Tags:** security, signing, certificates, trust_policy, admin_config, fail_closed, compliance

```
1. Fail closed on every security check (auth, authz, signatures, cert chains/revocation, integrity hashes); never fall back to
   unsigned, unauthenticated, or weakened modes on error.
2. Admin-managed security settings (trust store, cert server/pinning, signature enforcement, cipher/protocol floors, access
   policies) MUST NOT be overridable by user config, env vars, or CLI flags.
3. Artifacts crossing trust boundaries require cryptographic verification (Ed25519 or X.509 with explicit trust policy) and
   content hashes; never mutate a signed artifact in place — publish a new versioned artifact.
```

---

## Memory #CSF_250_001:

**Title:** Input validation, structural integrity, secret handling, and least privilege

**Tags:** security, validation, integrity, secrets, credentials, least_privilege, compliance

```
1. Validate all untrusted inputs at every boundary (schemas, lengths, bounds, encodings, headers, offsets, checksums) before use;
   reject malformed/truncated/wrong-kind inputs explicitly and verify structural/bit-flip integrity where hashes exist.
2. Never commit secrets, keys, or forge credentials into git, hooks, logs, crash dumps, fixtures, or AIP/SCTX resumes; load from
   approved secret stores or restricted runtime channels and zeroize sensitive buffers when done where supported.
3. Least privilege: run services, builds, and tools with minimum OS/network/FS permissions; never disable TLS verification,
   sandboxes, firewall, or MAC controls as a workaround.
```

---

## Memory #CSF_250_002:

**Title:** Security auditability, supply-chain pinning, and threat modeling

**Tags:** security, audit_trail, supply_chain, checksums, threat_model, compliance

```
1. Threat model before coding any change touching auth, crypto, network boundaries, sensitive persistence, or privilege
   separation (assets, trust boundaries, attacker assumptions, mitigations).
2. Supply-chain integrity: pin dependencies (lockfiles) and verify external downloads/toolchains/images against authoritative
   SHA-256 checksums; stop and ask user on any mismatch.
3. Auditability: security-relevant events (policy/config changes, auth failures, key/cert rotations, privilege grants, exports)
   emit structured, non-repudiable audit records free of raw secrets or unredacted sensitive PII.
```
