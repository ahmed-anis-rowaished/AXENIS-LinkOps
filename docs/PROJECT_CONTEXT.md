# Project context

AXENIS LinkOps is an independent AXENIS network infrastructure product for engineers, WISPs, ISPs and field teams. It covers discovery → identification → registration → configuration → deployment → monitoring → diagnostics → maintenance → replacement. Windows 10/11 x64 is the first target. Portability is desirable but is not a first-release requirement.

Version 1.0 is local and offline-first: SQLite; no account, login, cloud auth, remote database, mandatory server, subscription validation, Firebase, Supabase or external telemetry. Optional documentation and requested updates may use the internet. No network configuration or credentials go to third parties. Local monitoring and device work continue without internet.

Version 1.1 may add optional AXENIS identity and integration after 1.0 approval. Linking an account cannot imply uploading local data. AXENIS Web Platform, Control Plane, Mobile Applications and NetCard Manager are separate systems with **unverified** interfaces. No other AXENIS repository was inspected.

Out of scope: billing, CRM, subscriptions, vouchers, full RADIUS administration, accounting and ISP business management. Integration uses explicit future contracts.

The reference environment is a **design input, not verified live infrastructure**. See [network profile](NETWORK_PROFILE.md). No physical device was accessed or changed in P01-01. Open decisions and evidence needs are in the [risk register](RISK_REGISTER.md).
