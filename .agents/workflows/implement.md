# Implementation workflow

1. Implement a thin vertical slice through UI, command and service.
2. Keep core logic independent of Slint and Android.
3. Add typed error handling and cancellation where needed.
4. Add tests for success, failure and edge cases.
5. Run format, tests, Clippy and relevant Slint/Android checks.
6. Update feature status and documentation.
