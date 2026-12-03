# Contributing to TheyBanned.Me

We accept pull requests from forks. Follow the [project coding instructions](AGENTS.md) and include a test for each new feature.

## Local setup

Use Rust 1.99 or later. To match CI, use the latest releases of Rust 1.100, Node.js 26, and PostgreSQL 19.

1. Fork the repository and clone your fork.
2. Run `npm ci` in the repository root.
3. Run `cp .env.example .env` in a fresh checkout.
4. Create a local PostgreSQL database and set `DATABASE_URL` in `.env` to its connection URL.
5. Set `REPORT_LIMIT_SECRET` in `.env` to the output of `openssl rand -hex 32`.
6. Run `cargo run -- key:generate` to set the local application key.
7. Run `cargo run -- migrate`, then `npm run dev`.

For manual report submissions, configure Turnstile for your development hostname. See [report submission settings](README.md#report-submission-limits).

## Tests

Point `DATABASE_URL` in `.env.testing` at a dedicated local test database. The test suite refreshes the database and supplies its own Turnstile credentials.

Run `cargo test`. For frontend changes, run `npm run types:check`, `npm run check`, and `npm run build`.

## Submit a change

Create a branch from `main` in your fork. Push your change and open a pull request against `svyatov/theybanned.me:main`. Describe what changes for a visitor or contributor. Use fictional answers when demonstrating questionnaire changes.

## Governance

[Leonid Svyatov](https://github.com/svyatov) decides which changes to merge and when to release. The project has no designated successor.
