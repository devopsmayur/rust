# CodeRabbit Verify: demo guide for `feature/http-api-verify`

PR title: `feat: HTTP API and demo UI for charges and refunds (PAY-170)`

Review catches what the code *says*. Verify catches what the app *does*. This PR adds a runnable
service (port 3000, browser UI at `/`) whose bugs only show up when someone uses it.

## One-time Verify setup (CodeRabbit app, Cloud only)
1. Push the repo, open this PR. Make sure `rust-shared-contracts` is pushed with tag `v0.1.0` (the service builds against it).
2. App sidebar -> **Verify** -> make sure it appears (open beta; needs an Admin with a Review seat/trial and Coding Agent enabled).
3. **Environments**: create one, assign `devopsmayur/rust`, then set
   - Setup script: `scripts/verify-setup.sh`
   - Startup script: `scripts/verify-start.sh`
   - Prepare it until status is **Ready**. (If the image lacks Rust, install it in the setup script via rustup.)
4. **Verify -> Add repository** -> pick `devopsmayur/rust`, branch `main`, the environment above.
5. Repository **Test instructions** (paste):
   ```
   Start at http://localhost:3000 (the app is already running). No login. Use the Charge and Refund forms.
   Contract rules to verify: every charge needs an Idempotency-Key (missing key must be rejected with a 4xx);
   retrying a charge with the same key must return the same charge_id; invalid input (negative amount) must
   be a 4xx, not a 5xx; a refund must never exceed the original charge amount and unknown charge ids must be rejected;
   JPY has no decimals so a 1000 JPY charge fee should display as whole yen.
   ```
6. Leave Auto Verify off for the demo; trigger manually.

## Run it
- On the PR comment: `@coderabbitai verify`
- Or locally (before pushing): `coderabbit verify`
- Bonus: ask it to test the flow again after you fix one bug, to show pass/fail change.

## Bugs planted (behavior, not just style)
| What a user does | Expected | Actual (bug) |
|---|---|---|
| POST charge with empty Idempotency-Key | 400, key required | 200; server invents `auto-N` key (retries double-charge) |
| Charge with amount -5 | 400 | 500 Internal Server Error |
| Charge 1000 JPY | fee shown as whole yen (29) | `fee_display` "0.29" (hard-coded /100) |
| Refund 5000 on a 1000 charge | rejected | 200, remaining = -4000 |
| Refund unknown charge `ch_999` | 404 | 200, treated as 0 balance |
| Server log | no PII | prints raw `customer_id` |

The first five are visible in the browser; the last the review side flags from AGENTS.md.

## Demo flow (about 8 minutes)
1. Show the PR and CodeRabbit's normal review (it will flag several of these from AGENTS.md and the contract).
2. Say: "Review reads code. Now let's *use* the app." Comment `@coderabbitai verify`.
3. Show the Verify comment: bugs with reproduction steps, screenshots/recording, blockers (if any).
4. Fix one bug (e.g. reject missing key with 400), push, re-run verify, show it pass.
5. Close: "Review plus Verify, on the same PR, as evidence."

## Talking points
- Verify is **Cloud only** (GitHub Cloud / GitLab.com / Bitbucket Cloud); not GitHub Enterprise Server, not self-hosted. Review works in both.
- Verify has no `.coderabbit.yaml` settings; it's configured in the app.
- The tester can read environment variables/secrets: use test values only.
- Native mobile apps are not supported; web apps and services are.
