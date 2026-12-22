# Deployment and Testnet Evidence

**Current deployment status:** `NOT_VERIFIED`  
**Deployment performed in this phase:** `NO`

## 1. Current Evidence State

The accepted repository snapshot does not establish:

- a valid deployed scheduler Contract ID;
- a deployment transaction hash;
- a ledger sequence or transaction inclusion reference;
- an on-chain Wasm hash matching the current scheduler source;
- a reproducible source-to-Wasm build record;
- an independently verified Testnet invocation.

No deployment or state-changing network operation was performed during this documentation task.

## 2. Evidence Required Before a Deployment Claim

| Evidence field | Required record | Current status |
| --- | --- | --- |
| Network | Explicit Testnet or Mainnet identifier and passphrase/network context | `NOT_VERIFIED` |
| Contract ID | Canonical deployed contract address | `NOT_VERIFIED` |
| Deployment transaction | Hash and explorer/RPC verification URL | `NOT_VERIFIED` |
| Ledger reference | Ledger sequence and/or inclusion evidence | `NOT_VERIFIED` |
| Wasm hash | Hash of deployed Wasm and comparison to build output | `NOT_VERIFIED` |
| Source commit | Commit SHA used to build the Wasm | `NOT_VERIFIED` |
| Build toolchain | Rust, target, Soroban SDK, Stellar CLI, command | `NOT_VERIFIED` |
| Deployer authority | Non-secret account/contract context, where relevant | `NOT_VERIFIED` |
| Interaction evidence | Invocation details and verified result | `NOT_VERIFIED` |
| Screenshot provenance | Original file/source, capture context, contract/network identity | `NOT_VERIFIED` |

Never include private keys, seed phrases, secret values, or credentials in a report.

## 3. Historical README References

The Phase 01 README retains two external GitHub user-attachment references, labelled as unverified:

- [External screenshot reference 1](https://github.com/user-attachments/assets/9cd753b0-889a-4dcc-8e55-f4cc52a47486)
- [External screenshot reference 2](https://github.com/user-attachments/assets/93ac59fe-5dd0-4f22-83f4-2d0ffb3d179f)

Their content, network, contract identity, transaction association, and relationship to the current `SchedulerContract` have not been independently verified. They are not deployment evidence in this register.

## 4. Artifact Consistency

The root `notes.wasm` artifact exposes `create_note`, `delete_note`, `get_notes`, and `Note`. The current scheduler source exposes a different interface. The artifact must not be represented as a deployed or reproducible SchedulerContract binary until provenance has been established through a separately authorized build and verification task.

## 5. Evidence Chain-of-Custody Checklist

For a future deployment verification:

1. Identify the approved source commit and lockfile.
2. Build in a recorded environment with a compatible pinned toolchain.
3. Compute and preserve the Wasm hash.
4. Deploy only with explicit Owner authorization.
5. Record network, contract ID, transaction hash, ledger reference, and deployed Wasm hash.
6. Verify the contract interface and perform only Owner-approved test interactions.
7. Capture screenshots with enough context to link them to the transaction/network, while redacting secrets.
8. Preserve source and artifact provenance.

## 6. Deployment Gate

No Contract ID may be added to the README until the exact address and its deployment are verified. No inferred or reconstructed address is acceptable. Bootcamp submission compliance remains unknown until the official rubric and its evidence requirements are supplied.
