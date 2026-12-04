# TheyBanned.Me

TheyBanned.Me is a research project that collects anonymous reports from people who have lost access to an AI service.

- If you are still locked out, you can report an account ban, a verification request, or both. Bans include suspensions and closures.
- Choose Claude, ChatGPT, Gemini, Grok, or Copilot, or enter another provider.
- Complete the questionnaire in your browser without signing up. You can review and edit your answers before sending them.
- The questionnaire asks where you lived and where you last used the service. Separate questions cover where your card was issued and where your VPN connection appeared to originate, if applicable.

## Report an incident

[Open the questionnaire](https://theybanned.me/reports/new) and choose the provider that blocked your access. After you submit, the form displays "Report received". The [homepage](https://theybanned.me/) shows the total number of reports.

## Run locally

Use Rust 1.99 or later, Node.js with npm, OpenSSL, and a running PostgreSQL server. The [package manifest](package.json) lists supported Node.js versions. CI uses Rust 1.100, Node.js 26, and PostgreSQL 19.

1. Clone the project and install its frontend dependencies.

   ```sh
   git clone https://github.com/svyatov/theybanned.me.git
   cd theybanned.me
   npm ci
   ```

2. Create a development database with a PostgreSQL role that can create databases. This example uses a local server and your system username.

   ```sh
   createdb theybanned_dev
   export DATABASE_URL="postgres://$(whoami)@localhost/theybanned_dev"
   ```

3. In the same shell, generate local secrets, apply the migrations, build the assets, and start the server.

   ```sh
   export APP_ENV=local
   export APP_KEY="base64:$(openssl rand -base64 32)"
   export REPORT_LIMIT_SECRET="$(openssl rand -hex 32)"
   cargo run -- migrate
   npm run build
   cargo run
   ```

4. In a second terminal, request the homepage. An empty database gives this result.

   ```sh
   curl -fsS http://localhost:8000/ | grep -o '0 reports received'
   # 0 reports received
   ```

Open `http://localhost:8000/reports/new` to try the form. To submit a local report, configure Turnstile for your development hostname. For frontend development with live reload, see [Contributing](CONTRIBUTING.md).

## Report submission limits

Before serving requests, apply database migrations. For `theybanned.me`, set `TURNSTILE_SECRET_KEY` to the secret for the configured Cloudflare Turnstile widget. For another deployment, also set `TURNSTILE_SITE_KEY` and `TURNSTILE_HOSTNAMES`. The hostname list accepts comma-separated frontend hostnames. Keep local hostnames out of the production list. Restart the app after changing these settings.

Generate `REPORT_LIMIT_SECRET` with `openssl rand -hex 32`. Keep the same value across restarts and application instances. Changing it resets active limits.

If a reverse proxy supplies client addresses, set `TRUSTED_PROXIES` to its comma-separated IP addresses or CIDRs. Configure the proxy to overwrite incoming forwarding headers.

A successful report blocks further submissions from the same public IP for 24 hours. The application stores a keyed token and its expiry separately from reports. Run `cargo run -- schedule:run` every minute in production so the hourly cleanup can delete expired tokens. Tokens stop blocking submissions at expiry even if cleanup runs later. Proxy logs and database backups have their own retention settings.

## Help and project status

The findings page includes reports from all incident dates. New reports and changes to company verification appear on the next page load. Charts omit small groups and can withhold additional rows when totals would reveal a hidden count.

Use [GitHub Issues](https://github.com/svyatov/theybanned.me/issues) for questions and bugs. To report a security vulnerability privately, follow the [security policy](SECURITY.md).

[Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) · [MIT license](LICENSE.md)
