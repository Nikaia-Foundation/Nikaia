Result: done
Files: .github/workflows/suite.yml docs/formal-verification.md
Commit: ci: the certificates job writes packages/logic's R and S certificates as Alethe and checks them with Carcara on every push
Fixes: #4258
Changelog: The proof books' R and S certificates are checked by Carcara: tools/alethe writes each R and S certificate of packages/logic's book as an Alethe proof (lg_alethe_of, step by step, no hole) and the CI job certificates checks all 50,609 with Carcara 1.2.0 on every push to develop, failing on an invalid or unwritten one.
Reviewed: 55f0dfed89eca130fc6a53ad1af3980cb5e2049c522730e0d3bbb9bcc7262532
Pushed: local 4469be4edc474d06b807f951a2159536078f95a9
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
