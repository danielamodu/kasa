# GEMINI.md — Standing Agent Operating Rules

These rules govern every coding and planning session for **Kasa**:

1. **Read Context First:** At the start of every session, read [SPEC.md](file:///c:/Users/USER/Desktop/kasa/SPEC.md), [ARCHITECTURE.md](file:///c:/Users/USER/Desktop/kasa/ARCHITECTURE.md), and [TASKS.md](file:///c:/Users/USER/Desktop/kasa/TASKS.md) before touching any files.
2. **Strict Task Discipline:** Only work on tasks explicitly listed in `TASKS.md`, following milestone order unless the user explicitly reprioritizes.
3. **Log Before Acting:** If new work or a necessary subtask is discovered, add it to `TASKS.md` *before* starting implementation.
4. **Verify Before Ticking:** Never mark a task `[x]` in `TASKS.md` until you have executed its **Verification** step and observed it pass. Log any deviations, RPC discoveries, or design changes in [DECISIONS.md](file:///c:/Users/USER/Desktop/kasa/DECISIONS.md).
5. **Stop on Spec/Code Disagreement:** If existing code, `fnn v0.10.1` behavior, and `SPEC.md` / `ARCHITECTURE.md` disagree, **STOP immediately** and ask the user before improvising or silently changing behavior.
6. **Zero Mock Theater:** Never fake, stub, or mock Fiber Network RPC calls (`new_invoice`, `send_payment`, `settle_invoice`, `get_invoice`, `list_channels`) in any demo or production path.
7. **Key & Secret Hygiene:** Never commit private keys, `fnn` `ckb/key` files, `.env` files, or SQLite databases to git.
8. **Hackathon Timeline Integrity:** Do not write application code or initialize the build git history before **Dec 4, 2026** (official hackathon start).
