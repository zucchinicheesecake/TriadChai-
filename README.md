# Project Restructure Proposal

This document outlines a proposed new directory structure for the project, aiming to improve organization, maintainability, and scalability.

## Current Structure Analysis

The current project structure is functional but exhibits some limitations:

*   **Mixed Concerns:** Core blockchain logic is intermingled with infrastructure, economics, and application-specific code in the `src` directory.
*   **Deep Nesting:** Some directories have excessive levels of nesting, making navigation cumbersome.
*   **Lack of Clear Boundaries:** The separation between different functional areas (e.g., core, network, wallet) is not always distinct.
*   **Sierpinski-Crypto Integration:** The integration of the `sierpinski_crypto` crate could be more clearly defined within the overall project.

These factors can make it challenging for new contributors to understand the codebase and for developers to locate and modify specific components.

## Proposed New Structure

The proposed structure adopts a more modular and domain-driven approach:

```
.
├── Cargo.lock
├── Cargo.toml
├── GEMINI.md
├── .idx/
│   ├── airules.md
│   └── dev.nix
├── apps/
│   ├── miner/
│   │   └── src/
│   │       └── main.rs
│   └── wallet/
│       └── src/
│           └── main.rs
├── crates/
│   ├── core/
│   │   └── src/
│   │       ├── block.rs
│   │       ├── blockchain.rs
│   │       ├── fractal.rs
│   │       ├── genesis.rs
│   │       ├── geometry.rs
│   │       ├── hash.rs
│   │       ├── mempool.rs
│   │       ├── merkle.rs
│   │       ├── mod.rs
│   │       ├── storage.rs
│   │       ├── subdivision.rs
│   │       ├── transaction.rs
│   │       └── triangle.rs
│   ├── crypto/  # Moved sierpinski_crypto here
│   │   └── src/
│   │       ├── core/
│   │       │   ├── address.rs
│   │       │   ├── errors.rs
│   │       │   ├── mod.rs
│   │       │   └── validation.rs
│   │       └── lib.rs
│   ├── network/
│   │   └── src/
│   │       ├── load_balancing.rs
│   │       ├── peers.rs
│   │       ├── protocol.rs
│   │       ├── routing.rs
│   │       └── topology_optimization.rs
│   ├── wallet/
│   │   └── src/
│   │       ├── address.rs
│   │       ├── api.rs
│   │       ├── db.rs
│   │       ├── multisig.rs
│   │       ├── security.rs
│   │       ├── transaction_builder.rs
│   │       ├── utxo.rs
│   │       └── wallet.rs
│   └── ... (other functional crates: analysis, auditing, backup_recovery, compliance, compression, dao, dapps, economics, education, enterprise, forensics, gaming, geometry, governance, identity, interop, math, messaging, mining, ml, mobile, nft, oracle, payment, performance, portfolio, scaling, sdk, security, social, storage, ui)
└── tests/
    └── mining/
        └── mod.rs
```
## Reasoning Behind the Changes

*   **Clear Separation of Concerns:**
    *   `apps/`: Houses top-level applications (miner, wallet). These depend on the crates.
    *   `crates/`: Contains reusable libraries or modules. Each sub-directory within `crates` represents a distinct functional area (e.g., `core`, `network`, `wallet`). This promotes modularity and allows for easier testing and potential reuse in other projects.
    *   The `sierpinski_crypto` crate is renamed to `crypto` and placed within the `crates` directory, clearly identifying it as a core dependency.
*   **Reduced Nesting:** By grouping related files within dedicated crates, we reduce the overall depth of the directory structure.
*   **Improved Maintainability:** Changes within one crate are less likely to impact others, reducing the risk of unintended side effects. Bugs can be isolated and fixed more easily within their respective crates.
*   **Enhanced Scalability:** As the project grows, new functional areas can be added as new crates within the `crates` directory, maintaining a clean and organized structure.
*   **Easier Navigation:** Developers can quickly locate the code for a specific feature by navigating to the relevant crate directory.

## Migration Instructions

Migrating to the new structure involves the following steps:

1.  **Create New Directories:** Create the `apps/`, `crates/`, and their sub-directories as outlined in the proposed structure.
2.  **Move Files:** Carefully move the existing source files (`.rs` files) from the current `src` directory to their corresponding new locations within the `apps/` and `crates/` directories.
    *   Move the contents of the original `src/bin/miner.rs` to `apps/miner/src/main.rs`.
    *   Move the contents of the original `src/bin/wallet.rs` to `apps/wallet/src/main.rs`.
    *   Move the contents of the original `sierpinski_crypto/src/` directory to `crates/crypto/src/`.
    *   Categorize and move other files from the original `src/` directory into appropriate crates within `crates/`. For example, files related to consensus would go into a `crates/consensus/src/` directory.
3.  **Update `Cargo.toml`:**
    *   Modify the root `Cargo.toml` to define the workspace and include the new crates.
    *   Create a `Cargo.toml` file within each new crate directory (`crates/*/Cargo.toml` and `apps/*/Cargo.toml`).
    *   Update the dependencies in each crate's `Cargo.toml` to reflect the new structure and inter-crate dependencies. For instance, the `miner` and `wallet` apps will depend on the `core`, `network`, and `wallet` crates. The `wallet` crate might depend on the `crypto` and `core` crates.
4.  **Update Module Declarations:** Adjust `mod` declarations and `use` statements within the Rust code to reflect the new file locations and crate structure.
5.  **Test Thoroughly:** After moving files and updating `Cargo.toml` and module declarations, run comprehensive tests to ensure everything is working correctly.

**Example Root `Cargo.toml` (Partial):**

```
toml
[workspace]
members = [
    "apps/miner",
    "apps/wallet",
    "crates/core",
    "crates/crypto",
    "crates/network",
    "crates/wallet",
    # Add other crates here
]
```
**Example `crates/core/Cargo.toml` (Partial):**