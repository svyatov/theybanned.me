<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## Report submission limits

The report form uses the existing Cloudflare Turnstile widget for `theybanned.me`. Set its matching `TURNSTILE_SECRET_KEY` in the server environment and restart the app. For another deployment, configure `TURNSTILE_SITE_KEY` and set `TURNSTILE_HOSTNAMES` to its comma-separated frontend hostnames. Keep local hostnames out of the production list.

Set `REPORT_LIMIT_SECRET` to the output of `openssl rand -hex 32` and use the same value on all application instances. Changing it resets active limits. If a reverse proxy supplies client addresses, set `TRUSTED_PROXIES` to its IP addresses or CIDRs, separated by commas, and configure the proxy to overwrite incoming forwarding headers.

Run `laravel migrate` before serving requests. Run `laravel schedule:run` every minute in production so the hourly task deletes expired tokens. A successful report blocks new submissions from the same public IP for 24 hours. Expired tokens stop blocking submissions even if cleanup is delayed. The application stores the keyed token and expiry separately from reports. Proxy logs and database backups have their own retention settings.

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

If you discover a security vulnerability within Laravel, please send an e-mail to Taylor Otwell via [taylor@laravel.com](mailto:taylor@laravel.com). All security vulnerabilities will be promptly addressed.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
