# LumenPay Monorepo

Stellar-powered payments platform built with Turborepo.

## Structure

```
lumenpay-monorepo/
├── apps/
│   ├── web/          # Next.js 15 frontend (port 3000)
│   └── api/          # Express backend (port 4000)
└── contracts/
    └── lumenpay/     # Rust/Soroban smart contract
```

## Getting Started

### Prerequisites
- Node.js 20+
- Rust + `wasm32-unknown-unknown` target
- [Stellar CLI](https://developers.stellar.org/docs/tools/developer-tools/cli/stellar-cli)

### Install

```bash
npm install
```

### Dev

```bash
npm run dev          # starts web + api in parallel
```

### Build

```bash
npm run build
```

### Smart Contract

```bash
cd contracts/lumenpay
cargo test                          # run tests
stellar contract build              # compile to WASM
```
