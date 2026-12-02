# Letterwick product brief

Letterwick is a desktop email and calendar client for Linux, Windows, and macOS. Windows came first to give the project one platform on which to prove the experience. The application code should stay portable as the other desktop builds come online.

## Original priorities

These six priorities follow the order in which they were originally stated.

| Priority | What it means for planning |
| --- | --- |
| 1. Beautiful, configurable interface | Give Letterwick a recognizable desktop interface across all three platforms, with room for native differences. Let people adjust how they read and scan mail. Pane widths and inbox density are the first examples. |
| 2. Low memory footprint | Judge memory use on the installed app during ordinary work. Count the renderer and other child processes, and measure again after repeated mail and calendar switches. The original decision was to measure first and then set a budget. |
| 3. Easy for LLMs to work on | Make it practical for a coding agent to find the code that owns a feature, change it, and verify the result. The contributor guide and a reproducible end-to-end workflow give an agent a way to check its work. |
| 4. Open source | Develop Letterwick in the open. The project uses GPL-3.0-only. Open source was part of the intent, with secondary weight in the original stack discussion. |
| 5. A polished calendar | Give the calendar the same design attention as the inbox. A busy week should be easy to read, overlapping appointments should be distinguishable, and an event created from mail should be easy to find and edit. |
| 6. User-created plugins | People should be able to add capabilities themselves. The first example is an installable message action. A user-created action and the bundled example go through the same host interface. |

## The workflow that ties the priorities together

Start with Mara Chen’s *Studio walkthrough* email. Choose **Create event**, review the suggested date, time, and location, and change the time before saving. The week view should open on the appointment and show how it fits alongside existing commitments. **Back to email** should restore the folder, search, selected message, and scroll position. Reopening Letterwick should preserve the appointment and its link to the message.

This is a useful planning test because one ordinary task exercises the reader, the calendar, a plugin, and continuity between views. The offline prototype also makes the workload repeatable for memory comparisons. [Windows verification results](../results/README.md)

## Starting point for future plans

The [feature list](feature-list.md) translates these priorities into capabilities, proposed milestones and workflows to verify.

- **Mail and appearance.** The Windows prototype has a searchable, paged fixture of 10,000 messages, offline HTML reading with inline images, and saved pane widths and density. Modern Stationery is the current visual direction. Real accounts and synchronization are future planning decisions. [Inbox screenshot](../results/modern-stationery/inbox.png)
- **Calendar and extensions.** The five-day calendar supports all-day and overlapping events. The current manifest lets users install, disable, and remove message actions that open an event draft. Removing an action preserves appointments already created with it. Calendar provider support and broader plugin capabilities remain open. [Example manifest](../extensions/create-event.json)
- **Portability and memory.** Windows has an installed-app baseline. Linux and macOS still need equivalent workflow and memory checks. Compare the same workload and metric across releases, including a warmed-up session. The baseline records both private working set and private bytes. [Measurement method and baseline](../results/README.md)
