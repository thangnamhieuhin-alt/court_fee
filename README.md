# court_fee

## Project Title
court_fee

## Project Description
`court_fee` is a Soroban smart contract that brings court filing-fee management on-chain. Today, court clerks and legal-aid offices reconcile filing fees across spreadsheets, paper receipts, and siloed ledgers — making it hard to verify whether a filer has paid, whether a case was filed, or whether a fee waiver was legitimately granted. `court_fee` replaces that ad-hoc tracking with an auditable, tamper-proof state machine on Stellar: a court admin publishes a fee schedule, filers record payments against case ids, the court can grant waivers, and the clerk marks cases filed once the fee is settled.

## Project Vision
The long-term vision is a public-records layer for court filings that any authorized participant can trust without needing to call the clerk's office. By turning every state transition — fee set, fee paid, waiver granted, case filed — into an immutable on-chain event, `court_fee` becomes the source of truth for "did this case clear the filing desk?" Future extensions can attach document hashes, public notice publications, and integration with tokenized escrow so the same record that proves the fee was paid also routes the filing fee to the court's treasury.

## Key Features
- **Configurable fee schedule** — `set_fee` lets the court admin publish a fee (in stroops) per case type (e.g. `civil`, `appeal`, `probate`).
- **Filer payment recording** — `pay_fee` records that a filer has paid the configured fee for a specific `case_id` and `case_type`, returning the amount recorded.
- **Admin-granted waivers** — `waive_fee` lets the court admin mark a fee as waived on behalf of a filer, emitting a `waived` event with the case id and reason.
- **Filing confirmation** — `mark_filed` advances a case to `filed` once the fee is paid or waived, preventing double filings.
- **Public status queries** — `get_fee_status` returns `0` (unpaid) / `1` (paid) / `2` (waived) / `3` (filed) for any case id.
- **Fee schedule lookup** — `get_fee_amount` returns the current fee for a given case type, with `0` meaning "not configured".
- **Authorization enforced on-chain** — admin-only operations verify the caller against a stored admin address and require `require_auth()`, so no off-chain trust is needed.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** legal dApp — see `contracts/court_fee/src/lib.rs` for the full court_fee business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `<to be deployed on Stellar Testnet>`
- **Explorer template:** `https://stellar.expert/explorer/testnet/contract/...`
- **Screenshot of deployed contract on Stellar Expert:**
  `_(Screenshot of the contract page on Stellar Expert will appear here after deploy.)_`


## Future Scope
- **Real asset settlement** — integrate the Stellar Asset Contract (SAC) or a USDC trustline so `pay_fee` actually transfers the configured fee from the filer to the court treasury instead of just recording intent.
- **Per-case-type rules** — extend the fee schedule with deadlines, late-fee surcharges, and refund rules when a case is dismissed before filing.
- **Public notice hooks** — emit structured events that can be indexed by a frontend so citizens can verify that a case was filed without calling the court.
- **Multi-court support** — allow a court registry admin to register multiple `CourtFee` instances (one per court) and route filers to the right one based on jurisdiction.
- **Document hash anchoring** — accept a `Bytes` hash (e.g. SHA-256 of the filed PDF) and store it alongside the case status so the on-chain record is the same record the court archives.
- **Role separation** — split the single admin into `fee_admin`, `waiver_admin`, and `clerk` roles using Soroban's `require_auth` plus a role-mapping storage key.
- **Frontend dashboard** — a Freighter-connected page that lets a filer look up their case id, pay a fee, and download a receipt showing the on-chain status and the block-explorer link as proof of payment.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `court_fee` (legal)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
