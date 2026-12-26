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

## CI job

Not in the workflow yet: changing `.github/workflows` needs a token with the `workflow` scope. To add to `ci.yml`:

```yaml
  ui-tests:
    name: Browser tests
    runs-on: ubuntu-latest
    container: mcr.microsoft.com/playwright:v1.66.1-noble
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - run: npm ci
      - run: npm ci
        working-directory: tests/ui
      - run: npm test
        working-directory: tests/ui
      # once baselines/linux is committed: npm run visual
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        if: failure()
        with:
          name: playwright-report
          path: tests/ui/playwright-report
```
