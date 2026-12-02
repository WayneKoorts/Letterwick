# Letterwick feature list

Letterwick is a desktop-only mail and calendar client for Windows, Linux and macOS. A person should be able to connect an existing address, work through a busy inbox, send a reply with confidence, and turn a conversation into a meeting without losing their place. This list expands the [product brief](product-brief.md) into user-visible outcomes. Feature IDs can be referenced in issues, tests and release notes.

## Starting point

The Windows prototype searches and pages 10,000 fixture messages, opens bodies on selection, reads an offline HTML newsletter with inline images, and remembers pane widths and density. Its five-day calendar displays all-day and overlapping appointments. A message action can suggest an event, let the user edit it, and preserve the link back to the email after restart. Users can install, disable and remove declarative actions. The installed-app workflow and process-tree memory measurements are recorded in the [verification results](../results/README.md).

The capabilities below are **proposed development targets**. The starting point above identifies the portions already demonstrated. Three milestone names indicate when a capability should first be usable. They express a suggested build order, with no release dates attached.

| Milestone | What someone should be able to do |
| --- | --- |
| **Connected mail** | Use one real account for a complete receive, read, reply, file and search cycle. Work through a lost connection and restart. Keep the local mail-to-calendar workflow intact. |
| **Daily driver** | Manage work and personal accounts together, find old correspondence, handle a busy calendar, and use the client comfortably across the three target desktops. |
| **Extended** | Migrate larger archives, use specialist security features, or collaborate through providers that support shared resources and delegation. |

## Accounts, delivery and offline work

| ID | Milestone | Capability and expected behaviour |
| --- | --- | --- |
| AC-01 | Connected mail | **Connect an account.** Start with an email address, discover settings where available, and offer manual incoming and outgoing server settings. Support a secure sign-in method for the first supported provider. Verify both receiving and sending, explain which failed, and let the user retry. Keep the demo mailbox available separately. |
| AC-02 | Connected mail | **Receive and synchronize mail.** Discover folders and their roles, fetch recent summaries first, refresh on demand and in the background, and pick up changes made in webmail. An interrupted initial download can resume. Previously opened mail stays readable while newer mail arrives. |
| AC-03 | Connected mail | **Choose what is available offline.** Show online, offline, syncing, and sign-in-required states. Distinguish a cached body or attachment from one awaiting download. Users can read cached mail, write drafts and queue actions offline. Reconnect without losing edits or silently overwriting a conflicting change. |
| AC-04 | Connected mail | **Trust the Outbox.** Persist queued mail across restart. Distinguish waiting, sending, submitted and failed. Allow editing or cancelling before submission and explain how to recover from rejection. If the connection drops during submission and acceptance is uncertain, show that uncertainty and avoid an automatic duplicate. Reconcile the Sent copy with the provider. |
| AC-05 | Daily driver | **Manage several accounts and identities.** Add, rename, reorder, pause, reauthenticate and remove accounts. Offer unified and per-account inboxes, visible account identity, aliases, display names, Reply-To and a default sending identity. A reply uses the identity that received the message when available. Explain the fate of local drafts and queued work before account removal. |
| AC-06 | Daily driver | **Control sync and storage.** Choose subscribed folders, offline history and attachment download policy per account. Show last successful sync, progress, errors and disk use. Clearing downloaded copies leaves server mail intact and protects local-only drafts and queued operations. |
| AC-07 | Extended | **Broaden account compatibility.** Publish a tested provider matrix covering sign-in, folders or labels, send, search and offline edits. Evaluate dedicated Gmail and Microsoft 365 integration, JMAP, and POP retrieval for users with download-only or local-archive workflows. For POP, make the server retention policy explicit before the first retrieval. |

## Inbox, reader and attachments

| ID | Milestone | Capability and expected behaviour |
| --- | --- | --- |
| RD-01 | Connected mail | **Scan a mailbox.** Show sender or recipient as appropriate, subject, snippet, local date, unread state, flag and attachment indicator. Offer folder counts, date ordering, quick unread filtering and keyboard navigation. New mail arriving above the viewport preserves the current selection and reading position. |
| RD-02 | Connected mail | **Read real-world mail.** Render plain text and sanitized HTML, multipart alternatives, Unicode text and inline images. Show From, Reply-To when different, To, Cc and date, with expandable recipient lists. Long messages, missing images and malformed parts leave the rest of the message readable. |
| RD-03 | Connected mail | **Protect reading privacy.** Block remote images and other external loads by default, including tracking pixels. Offer explicit per-message loading and a revocable trusted-sender preference. Display the destination of a link before opening it in the system browser. Keep the fixture newsletter readable with zero external requests. |
| RD-04 | Connected mail | **Handle attachments.** Show filename, type, size and download state. Open in the associated app or save a copy to a chosen location. Support multiple attachments, clear progress and retry. Handle duplicate filenames and unavailable offline content without overwriting a file or losing the message. |
| RD-05 | Daily driver | **Follow conversations.** Toggle between individual messages and threads, include sent replies, expand a single message, and jump to the latest unread reply. Use reply relationships so unrelated messages with the same subject stay distinct. Show which messages a thread-level archive, mute or delete will affect. |
| RD-06 | Daily driver | **Inspect and reuse messages.** Find text in the open message, collapse quoted history, copy addresses, view full headers and raw source, print or save as PDF through the system dialog, and open or save an individual message as an EML file. Offer safe previews and Save All for attachments. |

## Compose and send

| ID | Milestone | Capability and expected behaviour |
| --- | --- | --- |
| WR-01 | Connected mail | **Start and answer mail.** Compose, reply, reply all and forward. Respect Reply-To, omit the user's own identities from reply-all where appropriate, keep Bcc recipients private, and make recipients and sending identity visible before sending. Forward attachments and let the writer remove them. |
| WR-02 | Connected mail | **Address and format a message.** Add, paste, edit and remove recipients in To, Cc and Bcc, with clear feedback for invalid addresses. Offer plain text and rich text with lists, emphasis, links, quoted replies and a plain-text alternative. Provide a saved signature and spellcheck. |
| WR-03 | Connected mail | **Recover drafts.** Autosave recipient, subject, body, identity and attachment state. Leave a draft, consult another email, then resume it after restart. Indicate unsaved changes and offer explicit discard. Surface missing attachment files before sending. |
| WR-04 | Connected mail | **Attach files.** Use a file picker, drag and drop, or paste an image. Show each file and its size, allow removal, and explain known provider limits before submission. Preserve the draft if adding a large or unreadable file fails. |
| WR-05 | Daily driver | **Undo or schedule a send.** Provide a configurable grace period before submission and return an undone message to its draft. Show scheduled mail with its time zone and allow editing or cancellation. Use provider-side scheduling when the account supports it. Otherwise, show “Letterwick must be running to send” when scheduling. If Letterwick reopens after the scheduled time, hold the message for review and require confirmation before sending. |
| WR-06 | Daily driver | **Handle repeat correspondence.** Offer per-identity signatures, different reply and forward defaults, reusable templates, forward as attachment, synchronized drafts where supported, and separate compose windows. Warn about a missing subject or a mentioned attachment and allow the sender to proceed. |

## Filing, search and follow-up

| ID | Milestone | Capability and expected behaviour |
| --- | --- | --- |
| OR-01 | Connected mail | **Triage and recover.** Mark read or unread, star or flag, archive, move, delete to Trash and restore. Support multi-select, range selection, keyboard actions, clear counts and undo for reversible operations. Distinguish moving to Trash from emptying it. Report partial failures in a batch. |
| OR-02 | Connected mail | **Manage folders.** Navigate account folders and create, rename, nest and remove user folders where supported. Map Inbox, Sent, Drafts, Archive, Junk and Trash to the correct provider folders. Explain the effect on contained messages before deleting a folder. |
| OR-03 | Connected mail | **Find mail.** Search sender, recipient, subject and cached body text. Make the folder or account scope visible and retain the query when opening a result. Distinguish an empty result from an incomplete offline index. |
| OR-04 | Daily driver | **Organize a large mailbox.** Apply multiple tags or categories, assign colours and names, pin folders or messages, and sort by sender, subject, size or date. Preserve provider label semantics so removing one label leaves other labels intact. Identify organization choices that exist only on this device. |
| OR-05 | Daily driver | **Search precisely.** Combine people, phrase, date range, folder, account, unread, flagged and attachment filters. Search across accounts, offer server search for uncached mail when available, and save a query as a live smart folder. Search results indicate the owning account and folder. |
| OR-06 | Daily driver | **Manage message filters.** Give each account an ordered list of named filters, modelled on Thunderbird. Create a filter from a sender or from scratch, edit it, enable or disable it, reorder it, and run it on a chosen folder. See [Message filter behaviour](#message-filter-behaviour). |
| OR-07 | Daily driver | **Mute threads and follow up on sent mail.** Mute notifications for a conversation and unmute it later. Set or cancel an in-app reminder on a sent message. Show it in Letterwick when due, or the next time Letterwick opens if it was closed. Let the user open the original conversation from the reminder or dismiss it. |
| OR-08 | Connected mail | **Handle unwanted mail.** Mark junk or not junk, move mail to or from the account's Junk folder, and recover false positives. Show whether feedback reaches the provider. Suppress remote content in junk. |
| OR-09 | Daily driver | **Manage unwanted senders and subscriptions.** Block or unblock a sender, report phishing where the account supports it, and offer unsubscribe when the message advertises a supported mechanism. Show the destination or sending identity and require a user action before contacting it. |

## People and contacts

| ID | Milestone | Capability and expected behaviour |
| --- | --- | --- |
| PE-01 | Daily driver | **Keep a local address book.** Without connecting a contacts service, save a sender from a message, create, edit or delete contacts, keep multiple email addresses per person, and search by name or address. Saved contacts remain available after an offline restart, including in recipient autocomplete. Distinguish saved contacts from recent recipients and let users forget an incorrect suggestion. |
| PE-02 | Daily driver | **Manage groups and portability.** Create contact lists, inspect the addresses a list expands to, merge duplicates with review, and import or export vCard and CSV with field mapping and a preview. |
| PE-03 | Extended | **Choose a cloud address book.** Offer optional two-way sync with iCloud Contacts as the first cloud service. Let people choose where new contacts are saved and show which book owns each contact. Connecting iCloud leaves existing local contacts on the device unless the user chooses to copy or move them. Keep cached contacts available offline. For shared directories, distinguish read-only results from editable contacts. |

## Calendar, invitations and tasks

| ID | Milestone | Capability and expected behaviour |
| --- | --- | --- |
| CA-01 | Connected mail | **Turn mail into an appointment.** From Mara Chen's *Studio walkthrough*, review the suggested date, time and location, change the time, and save once. Open the correct week with the event selected. Back to email restores folder, query, message and scroll position. Cancellation leaves no event. After restart, reopen the saved event and its source. Preserve this workflow with real accounts and after ordinary refiling. |
| CA-02 | Daily driver | **Plan a day or a busy week.** Provide day, work-week, full-week, month and agenda views with Today, date picker, event search and keyboard navigation. Create, edit, move, resize, duplicate and delete timed, multi-day and all-day events. Keep overlaps legible and provide a keyboard equivalent for dragging. |
| CA-03 | Daily driver | **Handle time and recurrence.** Support event time zones, travel, configurable week start and working hours. Create repeating events with an end date or count, edit or cancel one occurrence or a series, and preserve exceptions. Test a weekly meeting across daylight-saving changes and an all-day event viewed from another zone. |
| CA-04 | Daily driver | **Manage calendars and reminders.** Create, name, colour, overlay and hide calendars. Choose the destination calendar when saving. Set, snooze and dismiss reminders. Preserve reminder settings across sleep and restart. Deliver event alerts only while Letterwick is running, in accordance with UI-04. Identify read-only subscriptions and show the last successful refresh. |
| CA-05 | Daily driver | **Exchange invitations.** Recognize meeting requests in mail, preview conflicts, and accept, tentatively accept or decline. Create a meeting, invite attendees, send updates and cancellations, and show response status. Repeated delivery of an invitation or an older update must leave one event with the correct state. |
| CA-06 | Daily driver | **Bring an existing calendar.** Connect iCloud Calendar as the first writable service. Show sync state and pending offline edits. Also support ICS import and export and read-only feed subscriptions. Importing a file is a one-time copy, while a subscription continues to receive changes. |
| CA-07 | Extended | **Coordinate with others.** Display shared calendars with access rights, attendee free/busy times and suggested meeting slots. Add rooms or conferencing links when the provider supports them. Keep organizer and delegate identities visible when scheduling on another person's behalf. |
| CA-08 | Extended | **Use the To-do List sample plugin.** Add a task directly to the list or choose **Add to to-do list** from an email. Edit its title, choose an optional due date and in-app reminder, and mark it complete. A task created from mail links back to its source. Show due tasks alongside the agenda while keeping appointment times free. |

## Appearance, accessibility and the desktop

| ID | Milestone | Capability and expected behaviour |
| --- | --- | --- |
| UI-01 | Connected mail | **Make the workspace fit.** Build on Modern Stationery, saved pane widths and density. Keep text, actions and selection legible in a narrow window and with large text. Offer list and reader navigation by keyboard, visible focus, meaningful screen-reader names and status announcements. |
| UI-02 | Daily driver | **Customize reading and scanning.** Choose light, dark or system appearance, reader font and zoom, preview-line count, visible columns, and reading pane on the side, below or hidden. Restore preferences and window position across restarts, including after a monitor is disconnected. |
| UI-03 | Daily driver | **Work at desktop speed.** Support familiar platform shortcuts, a discoverable shortcut reference, context menus, opening messages in separate windows, and composing from a system mail link. Respect locale, date and time formats, high contrast and reduced motion. Check screen-reader reading order through inbox, compose and calendar on each target OS. |
| UI-04 | Daily driver | **Control interruptions.** Configure desktop notifications for new mail and calendar events, including sounds, badges, account or folder scope and preview privacy. Respect the desktop's quiet mode. Choosing Quit silences Letterwick until the user launches it again, including any future alerts already scheduled with the OS. Verify by quitting before an event reminder is due and letting its scheduled time pass. Opening a notification selects the exact account and item, or explains if it has since been removed. |

## Data ownership, security and shared work

| ID | Milestone | Capability and expected behaviour |
| --- | --- | --- |
| DS-01 | Connected mail | **Protect credentials and correspondence.** Use OS credential storage, encrypted transport and actionable certificate or sign-in errors. Keep message content, tokens and addresses out of routine diagnostics. Revoking access stops further sync and makes the next sign-in step clear. |
| DS-02 | Daily driver | **Back up and restore local work.** Export and restore mail, local-only folders, contacts, calendars, settings and action manifests. Explain what the backup contains and which accounts need fresh authorization. Verify a restore into a fresh profile, including an unsent draft and a linked mail/event pair. Restore queued mail for review before transmission. |
| DS-03 | Extended | **Move an existing archive.** Import and export bulk mail in MBOX, retain folder hierarchy and message dates, preview account or local-folder destinations, and report duplicates or skipped items. Allow a large import to be cancelled or resumed. Evaluate proprietary archive formats separately. |
| DS-04 | Extended | **Sign and encrypt messages.** Evaluate OpenPGP and S/MIME for the intended users. For each supported format, cover key or certificate setup, recipient validation, signing, encryption, verification, expiry and recovery. Keep the security state visible when replying or forwarding. |
| DS-05 | Extended | **Use shared mailboxes and account services.** Open a shared inbox, see access rights and distinguish sending as a mailbox from sending on behalf of its owner. Offer provider-managed automatic replies with start and end times, server-side rules and optional delivery or read receipt controls where supported. Clearly identify the account affected. |

## Extensions and release quality

| ID | Milestone | Capability and expected behaviour |
| --- | --- | --- |
| EX-01 | Connected mail | **Keep user actions first-class.** Install, inspect, enable, disable, replace and remove a manifest in Preferences. Show its identity and requested capabilities, explain invalid files, and apply the same validation to bundled and user actions. Removing an action preserves all mail and events created with it. |
| EX-02 | Daily driver | **Make an action practical to author.** Publish the versioned manifest contract, the Create event example and an offline way to exercise it. Use the planned To-do List sample (CA-08) to identify the next capabilities a plugin author needs. Document additions as they become available to all authors. Surface incompatible versions and failed actions without disrupting the reader. |
| QA-01 | Connected mail | **Keep ordinary work light.** Aim for roughly 600 MB or less during ordinary, warmed-up Windows use, based on the user's Thunderbird reference. Continue paging summaries and loading bodies on demand. Retain the installed-app fixture checks at settled inbox, newsletter open, event creation and repeated round trips. Measure first sync and large-attachment peaks separately. See the [Windows memory target](#windows-memory-target). |
| QA-02 | Daily driver | **Ship and recover on each desktop.** Verify install, update, uninstall, profile migration, default mail handler and the mail-to-calendar workflow on Windows, Linux and macOS. Exercise account setup and OS credential storage on each. Document comparable platform memory measurements and retain historical results for each OS. |
| QA-03 | Connected mail | **Keep changes reproducible in the open.** Maintain GPL-3.0-only licensing, documented feature ownership and one reproducible verification entry point per workflow. Use fictional messages, a deterministic clock when needed, and repeatable account scenarios for receive, send, reconnect and restart so contributors and coding agents can verify changes without personal credentials. |

## First development slices

1. **Receive a message over local IMAP.** Connect a clean Letterwick profile to a disposable mailbox on the local development server. Deliver a known message, sync it, open it, then restart offline and reopen it. Compare the settled inbox with the fixture baseline. Covers AC-01–03, RD-01–03, DS-01 and QA-01.
2. **Reply from a train with intermittent connectivity.** Write a reply with an attachment, restart offline, edit it, reconnect and submit. Check what the recipient received, the Sent copy, and recovery from a connection loss during submission. Covers AC-04 and WR-01–04.
3. **Clear a crowded inbox.** Search for a correspondent, bulk-file a selection, undo, restore a trashed item and correct a junk decision. Verify the resulting folder and flag state from another client. Covers OR-01–03 and OR-08.
4. **Schedule from the same conversation.** Run the Mara workflow, including cancel, save, app restart and action removal, then repeat it from a filtered real mailbox. Test keyboard-only navigation and measure the installed app after repeated round trips. Covers CA-01, UI-01, EX-01 and QA-01–03 as applicable to Windows.
5. **Use it for a working week.** Add a second identity and account, reply from the unified inbox, find an old attachment, accept an updated recurring invitation, and verify the calendar after a time-zone change. This exercises the daily-driver features together before expanding provider coverage.

## Agreed mail target and development sequence

The first external compatibility target is the user's personal IMAP mailbox hosted at **Opalstack**. Develop the connected-mail workflows against a **local IMAP service** before connecting Letterwick to any external mail service. A VM, WSL or a Podman container are all acceptable ways to run it. The server software and runtime remain implementation choices.

For the reply and filing slices, use local SMTP submission with delivery confined to disposable test mailboxes. This lets a developer inspect both the recipient's Inbox and the sender's Sent folder, interrupt a connection, and reset the accounts for another run. Once receive, reply, filing and reconnect work locally, check Opalstack's sign-in settings, folder mapping and Sent-copy behaviour against the hosted account.

## First calendar service

iCloud Calendar is the first target for two-way calendar sync. For the first acceptance check, create an appointment from Mara's email in Letterwick and save it to a chosen iCloud calendar. Open that calendar in iCloud on the web from a desktop browser, change the appointment time, and sync Letterwick. Its week view should show one appointment at the revised time, still linked to Mara's message. Verify recurring invitations, attendee responses and cancellations separately under CA-03 and CA-05.

## Address book choices

People can keep contacts locally in Letterwick or choose iCloud Contacts. Verify both choices from the same everyday task. With a local book, save a sender, restart offline, and address a new message using the saved contact. With iCloud selected, save a sender there, edit their address in iCloud Contacts from a desktop browser, and verify Letterwick offers the updated address after sync. A contact saved only in the local book should still appear only there.

## Message filter behaviour

Letterwick runs the account's filters locally as it receives new Inbox mail. If Letterwick is closed when mail arrives, it evaluates that mail on its next sync. A move to an IMAP folder then appears in webmail and in other desktop mail clients after they sync. Provider-managed rules in DS-05 are a separate account feature. The interaction model follows [Thunderbird's message filters](https://support.mozilla.org/en-US/kb/organize-your-messages-using-filters).

- **Choose when to run.** Default to new Inbox mail and manual runs. A manual run targets the folder the user picks. Saving a filter leaves existing messages alone until the user runs it on them. Also support filters triggered by sending or archiving, scoped to the messages involved, and a choice of running before or after junk classification when available.
- **Build a condition.** Choose a field, comparison and value. Combine conditions with “all” or “any”, or explicitly match every message. Include sender, recipients, subject, custom headers and body, with comparisons appropriate to each field. For example, a user can match an exact sender address, a phrase in the subject or membership in an address book.
- **Choose actions and their order.** Let one filter perform several actions, such as tag and then move, copy, flag, mark read, delete or forward. Support stopping later filters for a matched message. Show the effective action order if a move or delete would prevent a later action from running.
- **Check the result.** Preview matches before a manual run and offer a filter log showing which filter acted, what it did and any failure. Verify on the local IMAP service with a rule that tags a newsletter and moves it into Newsletters. Deliver matching and nonmatching mail while Letterwick is closed, reopen it, and check the folder from a second client. Reconnecting again should leave a single filed copy. An older matching message should move only after an explicit manual run.

### Acceptance example — Featlet catch-all

Opalstack routes mail for any address at `featlet.com` into the user's personal mailbox. The user can create a filter on that account with the condition **any recipient's domain equals `featlet.com`** and the action **move to the `featlet` mailbox**. Compare the domain of each recipient address case-insensitively.

| Message delivered to the local test Inbox | Expected after Letterwick syncs |
| --- | --- |
| To `support@featlet.com` | Appears once in `featlet` and leaves Inbox. |
| To a personal address, with Cc to `new-alias@FEATLET.COM` | Moves to `featlet` without adding the new alias to the filter. |
| From `support@featlet.com`, addressed only to a personal address | Stays in Inbox. |
| To `help@notfeatlet.com` or `help@featlet.com.example` | Stays in Inbox. |

For Bcc or forwarded mail, the original catch-all address may be absent from To and Cc. During Opalstack compatibility testing, check which delivery headers preserve it before promising coverage for those messages. Run the examples against the local IMAP service first and verify folder membership from a second client.

## Windows memory target

The user observes roughly 500–600 MB in Thunderbird with their own mailbox on Windows. Use the upper end as a planning ceiling for Letterwick after sync has settled and the user has spent time reading mail and switching to the calendar. The Windows counter and process coverage behind the observation are still unknown.

For a repeatable comparison, run the installed versions of both clients on the same Windows machine against equivalent copies of the local IMAP test mailbox, with comparable offline history. Record the mailbox size and measure settled idle use and the same sequence of mail and calendar actions. Report private working set and private bytes separately in MiB for each client's entire process tree, including Letterwick's WebView2 processes. Report first-sync and attachment peaks separately from warmed-up readings. Use matching counters, units and process coverage before turning the approximate ceiling into a release threshold. Keep the [offline prototype baseline](../results/README.md) for tracking regressions across Letterwick releases.

## Second sample plugin — To-do List

Create event demonstrates a single action on a message. To-do List should demonstrate how an independently installable plugin can provide a list that persists across restarts, accept a task from the reader, and deliver an in-app reminder. Develop the sample through the same documented extension interface available to other authors. Start with the existing declarative manifest and use this workflow to decide which additions it needs.

**Acceptance check.** Install the sample and open Mara's *Studio walkthrough* email. Choose **Add to to-do list**, title the task “Send Mara the revised floor plan”, and set a reminder. Quit before it is due. Letterwick stays quiet while closed. On reopening, find the overdue reminder in the app, follow the task back to Mara's email, then mark it complete. Verify it leaves the open list and the reminder does not recur. Disable and re-enable the sample and confirm the completed task is preserved.

## Decisions to make before the affected work

| Decision | Suggested starting point and evidence to collect |
| --- | --- |
| Linux and macOS memory targets | Establish a baseline for the same connected workload on each desktop before choosing platform-specific thresholds. |

The coverage comparison used first-party guides for multi-account and offline mail, everyday message actions, delayed sending, follow-up and delegation. The milestone assignments are proposals for Letterwick. [Thunderbird overview](https://support.mozilla.org/en-US/kb/getting-started-thunderbird) · [Thunderbird main window](https://support.mozilla.org/en-US/kb/getting-started-thunderbird-main-window) · [Apple Mail sending options](https://support.apple.com/en-ie/guide/mail/mlhlp1098/mac) · [Outlook scheduling and delegation](https://support.microsoft.com/en-us/outlook/sharing/new-outlook-tips-for-executive-admins-and-delegates)
