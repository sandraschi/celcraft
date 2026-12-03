# Clean room

**Status:** in force. Restored on 2026-12-03 on Sandra's instruction ("bring it back to clean-room"), after one day in which reading the reference's source had been allowed.

**Reference** means OpenToonz and its forks, including Tahoma2D, which is the one installed on the development machine.

## The rule

CelCraft's code is written from black-box observation of the reference only. Nobody who writes or reviews CelCraft code reads the reference's source.

**Allowed sources**

- Running the reference's programs (GUI and the headless render, convert and cleanup tools) and looking at what they do and write.
- Files the reference writes or reads, including the official sample scenes (kept locally under `demo-output/oracle/`, never committed).
- The official user manual and the reference's visible user interface.
- Public facts that are not about the reference's code, for example the licence of a compression library.
- Third-party format descriptions only if they say they were made from files, not from the source. When in doubt, do not use them.

**Not allowed**

- The reference's source code, in any repository or fork, including reading it on a website.
- Decompiling or disassembling the reference's executables and libraries.
- The sealed material listed below.

Matching names, file layouts and visible behaviour is fine; that is what interoperability means. Copying code, or writing code from knowledge of the code, is not.

## What happened (the record)

1. **2026-12-02, 00:22:** Sandra allowed reading the source (decision D1 in `docs/plans/README.md`).
2. One working session (`https://claude.ai/code/session_018dTunmhgVshznmLsikiJ2n`) downloaded part of the upstream repository at commit `7dc554613a3a`. It read the painted-level reader and writer, the raster codec, the colour-mapped pixel definition, palette saving and loading, scene and level-column saving, and the argument definitions of the three headless tools. It wrote what it learned into plans 00 and 01 (commit `b392e70`).
3. **No code was ported, copied or written from that knowledge.** No CelCraft code was committed after the reading: commit `b392e70` changed documents only, and it was the last commit before this restoration.
4. **2026-12-03:** Sandra reversed the decision. The downloaded source was deleted from the workspace. The findings were removed from the working documents (the commit that adds this file). `NOTICE` never needed the upstream notice, because nothing was ported.

## Sealed material

Do not read these. They are listed so that they can be avoided, not consulted.

- The changes made by commit `b392e70` to `docs/plans/00-oracle-harness.md` and `docs/plans/01-file-interop.md`. In practice: do not run `git show b392e70`, and do not read the history of those two files across that commit (`git log -p`, blame, the GitHub history view).
- The transcript of the session named above.

The sealed text still exists in git history. Rewriting `master` to remove it would need a force push and Sandra's explicit yes; it has not been done.

## Who may do what

- **Tainted:** the session named above, under any model. Switching the model inside a conversation keeps its context, so the continuation is tainted too. A tainted session may work on anything except reading and writing the reference's file formats and the interface of its tools: plan 01, and the parts of plan 00 that interpret file bytes or tool arguments.
- **Clean:** a new session that has read only the current documents. Plan 01 and those parts of plan 00 must be done by a clean session.
- When you start, say in your handover whether you are a clean session.

## Evidence for every format fact

Every statement about the reference's files or tools in `docs/plans/*`, in code comments or in tests says how it was observed: which file and byte offset, which command and its output, which manual page. A fact without evidence is removed, not kept "until checked".

## The honest limit

This is a procedural wall, not a perfect clean room: one session saw the source for a day, and the git history holds the notes. The claim CelCraft can make is exactly this:

> No CelCraft code is derived from the reference's source. Its file-format and tool-interface code is written by sessions that have not seen the source, from black-box observation.

Do not claim more than that. This is not legal advice. The reference's licence (BSD 3-Clause) would have permitted porting with attribution; staying clean-room is a project choice, not a legal requirement.
