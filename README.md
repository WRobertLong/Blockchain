# Rust-Blockchain-Core

A research-oriented implementation of blockchain primitives in Rust, focusing on cryptographic efficiency and statistical validation of network properties.

## Current Features
- **Montgomery Reduction:** Optimised implementation of Montgomery reduction for `KYBER_Q` (3329), providing efficient modular arithmetic essential for lattice-based post-quantum cryptography.
- **Precision Testing:** Includes a comprehensive test suite to ensure results remain within the valid `[-Q/2, Q/2]` range.

## Roadmap & Architecture
This repository serves as the engine for a broader blockchain prototype, integrating with specialised statistical models to validate:
- **Consensus Properties:** Analysing inter-block time distributions (Poisson processes).
- **Security Metrics:** Quantifying double-spend risks and fork rates under simulated network latency.

## Integration
This project leverages my flagship [Statistics Library](https://github.com/WRobertLong/statistics) for advanced modeling of distributed ledger performance.