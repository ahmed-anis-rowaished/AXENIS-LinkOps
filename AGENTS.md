# Agent instructions

Before work, read this file, docs/PROJECT_CONTEXT.md, docs/ARCHITECTURE.md, docs/IMPLEMENTATION_STATUS.md, docs/ROADMAP.md and relevant ADRs. Verify the Git branch, origin and working tree. Preserve existing changes, remain within the assigned prompt, and stop at its boundary. Do not modify unrelated repositories or force-push.

Use docs/DEVELOPMENT_WORKFLOW.md. Add meaningful tests for implementation work, record actual results and failures, update relevant documents and implementation status, and record unresolved blockers. Distinguish **Implemented**, **Simulated**, **Verified**, **Hardware tested**, **Blocked**, **Deferred** and **Not started**. Never hide incomplete functionality or claim readiness without evidence.

Prohibited: unrequested phase expansion; fabricated production device responses; hardcoded production credentials; unsupported compatibility claims; silent security bypasses; automatic destructive operations or production network changes; skipped failed tests; mandatory cloud dependencies for local work; invented AXENIS APIs; force-pushing. Device writes require explicit scope and operator authorization. Never weaken isolation or management firewall policy for convenience.

Current boundary: P01-03 is the local database and security foundation only. SQLite migrations, local repositories, user-scoped DPAPI vault, protected database backup, isolated recovery, read-only native status and minimal status UI may be implemented and tested. No device protocols, discovery, provisioning, monitoring service, full dashboard, physical network interaction, cloud identity or production restore command. P01-04 requires a separate assignment.
