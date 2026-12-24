Result: partial
Files: crates/nikaia/tests/it/project.rs
Commit: it: an std entry evicted whole from the shared cache is not a write
Body: a_second_project_links_the_std_the_first_one_built compared every std in the shared test cache, and the cache over its 2 GB limit prunes older entries while the suite runs; an entry gone whole is skipped, a file gone or moved inside a kept entry still fails.
Pushed: local d41903ee012da99e659e63926655f056f88b2c94
Tests: cargo test it: project::a_second_project and keeps:: 34 passed
Gate: green
Reviewed: 835cc1a7c9366b0d4dd8888fbe9eb6257ab5d06bd1cb837956f2fc3e14de98fc
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDsuoz7TVfFyq5Gg8UE
