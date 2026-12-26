# Browser tests

Playwright tests for the Landing, Personal and Business web apps: main flows, accessibility (axe, WCAG A and AA,
serious and critical problems) and screenshots. The API is answered by `support/api.ts`, so no gateway or database is
needed. A call that a test did not describe fails that test. Tests against the running stack are in `tests/e2e`.

```
npm ci                                  # in the repository root, for the apps
cd tests/ui && npm ci
npx playwright install chromium
npm test                                # flows and accessibility
npm run visual                          # screenshots against baselines/<system>/
npm run visual:update                   # after an intended change of appearance
```

## Screenshot baselines

Text is drawn differently on each system, so baselines are kept per system and CI compares the Linux ones. None are
committed yet. Make them in the same image CI uses, look at every picture, then commit `baselines/linux`:

```
docker run --rm -it -v "$PWD/../..:/repo" -w /repo mcr.microsoft.com/playwright:v1.66.1-noble \
  bash -c "npm ci && cd tests/ui && npm ci && npm run visual:update"
```

Mounting the repository this way replaces its `node_modules` with Linux ones; use a separate clone.

## CI

`ui-tests` in `ci.yml` runs the flows and accessibility checks on every pull request, and uploads the screenshots it
takes as the `ui-tests` artifact. Once `baselines/linux` is committed, change its screenshot step to `npm run visual`.
