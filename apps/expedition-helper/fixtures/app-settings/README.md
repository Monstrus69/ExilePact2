# What the section "Updates" shows, one file per state

Each is an `AppSettingsView` as `eh-app` sends it on `eh:app-settings`: one file
per state of the check (`idle`, `checking`, `up-to-date`, `available`,
`no-release`, `failed`) and one, `install-<state>`, per state of an install that
has a line of its own. The install states `none` and `ready` are in `idle.json`
and `available.json`; `failed.json` keeps the newer version known before.

`crates/eh-app/tests/updates.rs` (`app_settings_fixtures_are_what_the_app_sends`)
makes them by driving the app against a GitHub of its own, which serves the shared
signature fixtures (`apps/shared/fixtures/signing/`). The running version is
always 1.0.0, whatever the app's is, and the newer one 1.3.0, which those files are
signed for. The test fails when a file is not what the app sends, and on any other
JSON file here. After a deliberate change, write them again and read the
difference:

```sh
EH_UPDATE_FIXTURES=1 cargo test --manifest-path apps/expedition-helper/Cargo.toml --locked -p eh-app --test updates
```

The page tests and `npm run corner-safety` draw them, over the view
`window-prices-off`, and so does the preview: `/?state=updates-<name>`.
