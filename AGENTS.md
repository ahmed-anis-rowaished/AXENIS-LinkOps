# Agent instructions

Before work, read this file, docs/PROJECT_CONTEXT.md, docs/ARCHITECTURE.md, docs/IMPLEMENTATION_STATUS.md, docs/ROADMAP.md and relevant ADRs. Verify the Git branch, origin and working tree. Preserve existing changes, remain within the assigned prompt, and stop at its boundary. Do not modify unrelated repositories or force-push.

Use docs/DEVELOPMENT_WORKFLOW.md. Add meaningful tests for implementation work, record actual results and failures, update relevant documents and implementation status, and record unresolved blockers. Distinguish **Implemented**, **Simulated**, **Verified**, **Hardware tested**, **Blocked**, **Deferred** and **Not started**. Never hide incomplete functionality or claim readiness without evidence.

Prohibited: unrequested phase expansion; fabricated production device responses; hardcoded production credentials; unsupported compatibility claims; silent security bypasses; automatic destructive operations or production network changes; skipped failed tests; mandatory cloud dependencies for local work; invented AXENIS APIs; force-pushing. Device writes require explicit scope and operator authorization. Never weaken isolation or management firewall policy for convenience.

Current boundary: P01-02 is the desktop foundation only. The Tauri screen and read-only native status command may be implemented and tested. No SQLite migrations, credential vault, device protocols, discovery, provisioning, monitoring service, full dashboard or physical network interaction. P01-03 requires a separate assignment.
