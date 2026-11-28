# twinpeaks-compare

Measures `twinpeaks` on main (Alex's design) against the _single-root_
variant from the twin-peaks-tweaks spike, on the same workloads and with the
same primitives.

```sh
nix develop                                   # from the repo root
cd compare
cargo test --release                          # structural ⇔ concrete cross-checks
cargo run --release --bin report -- out.json  # byte and state tables
cargo bench                                   # CPU (criterion)
```

## The two designs

|                       | Alex (main)                                                                                     | Single root (spike)                                                    |
|-----------------------|-------------------------------------------------------------------------------------------------|------------------------------------------------------------------------|
| Log                   | One sequence per writer (process). A new session is a new sequence with a fresh random `K_root` | One log per (device signer, document), spanning sessions               |
| Signatures            | One σ per newly completed peak. Peaks are never bagged                                          | One σ per commit over the bagged root. The previous σ is discarded     |
| Index                 | MMR peaks, each signed separately                                                               | The same MMR peaks, bagged oldest first under one σ (lag 0; the spike proposed lag 2, kept as a parameter) |
| Salts                 | GGM tree per sequence, fresh random root, never persisted                                       | One GGM tree over 2^64 positions, root = `KDF(sk, "salt-root", doc)`   |
| Cross-session merging | Adoption: a new sequence re-salts older commits under its own root (§6.5)                       | Not needed: one log                                                    |
| Concurrent writers    | Many per key, no coordination                                                                   | One per (device, document), by lock or a certified per-process subkey  |
| Redaction             | Any subset of a peak (keyless slicing)                                                          | Prefix forks of a log (plus reified segments)                          |

## Fairness rules

- Both designs use twinpeaks' own BLAKE3 domain hashes, `MerkleStack`, cover
  iterator, 16-octet GGM seeds and `ed25519-dalek` 2.x with `verify_strict`.
- Bytes are _framed_: signatures, seeds and digests, plus the fixed header
  each proof needs (indices, sequence IDs, flags, LEB128 run lengths). Neither
  side counts the author key, the document ID or the commit digests, which
  both ship identically.
- The spec's "payload" (without headers) is in the JSON as well.
- Alex's adoption policy is not in the crate (it is non-normative), so the
  model runs three: none, the spec's tiered policy (τ = 8 and 10), and full
  adoption at each session's first step (the state lower bound).

## Layers and checks

Each design has a structural cost model, which scales to 10^8 commits, and a
concrete implementation. Tests pin them together:

- `alex::Model` matches `twinpeaks::Writer` on new peaks and loose-proof
  hashes, including multi-peak adoption steps. It matches
  `twinpeaks::slice_proof_with` on seeds, hashes and run lengths for redacted
  and non-redacting slices.
- `single_root::shape` matches the concrete `RangeProof` for every range with
  `n ≤ 40`, and every such proof verifies. A tampered proof is rejected, and
  the holder rejects a bad block seed.

## Workloads

From the spike's `sim/sessions.py`, with session lengths drawn lognormally:

| Scenario   | Sessions | Median commits per session | σ   | Runs |
|------------|----------|----------------------------|-----|------|
| typical    | 40       | 700                        | 1.5 | 20   |
| long-lived | 1000     | 700                        | 1.5 | 5    |
| bot        | 60       | 1.5 M                      | 0.7 | 3    |

Sedimentree fragments close at commits whose digest has `level` leading zero
bits, so they average 2^level commits. Each fragment stores, for its author,
the proofs that exist when it closes:

- Alex: retained peaks per §7.5 / §8.2, as non-redacting boundary slices.
- Single root: the exact σ (signed at the fragment's last commit).

## What is _not_ modelled yet

- Concurrent writers (tabs). Alex supports them natively. The single-root
  design needs a lock, or per-process subkeys (one log and one certificate
  each).
- Same-signer forks (reified segments) in the single-root design.
- The `uncompacted` qualifier in the tiered policy. Adoption here ignores
  fragment sealing.
- Restore and clone hazards: single-root salts are deterministic, so a writer
  that restarts without learning its latest `n` reuses salts. That is a
  security property, not a byte cost.
