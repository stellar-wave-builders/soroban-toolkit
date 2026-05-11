# stellar-wave-builders/soroban-toolkit

## The Pitch
The Soroban Toolkit introduces a decentralized, time-locked vault protocol that solves the problem of secure, automated escrow and delayed asset distribution on the Stellar network. By leveraging Soroban smart contracts, developers and organizations can easily deposit Stellar Assets (SAC) into a trustless vault that guarantees funds are only released to a designated administrator after a specified timestamp has passed.

## Wave Integration
We actively participate in the **Stellar Wave** program! Contributors can earn points and rewards by working on issues tagged with the `Stellar Wave` label. Our repository is integrated with the Drips bot, which automatically tracks your meaningful contributions and rewards you for helping to build and improve the Soroban ecosystem.

## Technical Stack
This monorepo is built to provide a seamless full-stack developer experience:
- **Turborepo**: High-performance build system for fast and scalable monorepo orchestration.
- **Soroban**: Rust-based smart contract platform for the Stellar network.
- **Next.js**: React framework for building our responsive dApp frontend dashboard.
- **pnpm**: Fast, disk-space efficient package manager.

## Setup

To get started with local development, follow these copy-paste commands:

### 1. Install Dependencies
```bash
pnpm install
```

### 2. Build the Soroban Contracts
```bash
cd contracts/vault-protocol
cargo build --target wasm32-unknown-unknown --release
# or using the stellar CLI:
stellar contract build
```

### 3. Start the Web App
```bash
pnpm run dev
```
