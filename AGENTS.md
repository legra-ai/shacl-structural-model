# Release approval

Every minor and major version increase requires the user's explicit approval of
the exact level, version and release scope before changing that number or
publishing it. General permission to implement, merge, maintain, or release does
not suffice. Preserve accurate breaking-change markers and stop at the
release-approval gate. Never approve an environment through owner credentials
without that specific user authorization. Patch releases are fully automatic.

## Patch-only automated releases

Automated releases are always patch releases, features and
breaking changes included: release planning and preparation both use
`release-bump: patch`, which caps each releasable change at a patch, so
releases publish automatically without a release-approval review. Keep
breaking-change markers accurate. Whether a minor or major release is needed is a
manual decision the owner makes; automation and agents never make or request
it. Do not add
migrations or compatibility paths for hypothetical consumers.
