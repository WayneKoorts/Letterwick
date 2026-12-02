# Letterwick v0.1 Windows prototype results

**The installed app completed the offline mail-to-calendar workflow in three independent fixture profiles.** The test used Mara’s source message to create a Thursday event, changed the start to 14:30, saved it, verified its time and uniqueness, and returned to the email. It also created an event in another week from a scrolled, filtered archive and verified the folder, query, message title and scroll offset on return.

## Memory

Ranges across three runs of the Windows x64 NSIS release. Units are MiB, summed across the app process and its descendants including WebView2. Private working set measures private resident pages; private bytes measures committed private memory.

| Checkpoint | Private working set | Private bytes |
|---|---:|---:|
| Settled inbox, 10,000 messages | 85.6–85.9 | 197.6–200.1 |
| Sampled peak opening the newsletter and creating the event | 113.5–125.3 | 262.0–281.1 |
| Settled inbox after 20 calendar round trips | 146.8–147.6 | 262.6–263.4 |

Use the warm-session figures for planning. The extended third run reached **187.3–190.8 MiB resident and 303.4–304.7 MiB committed** at checkpoints 40, 60, 80 and 100. Renderer counters stayed at 606 nodes and 35 listeners at each checkpoint. After forced collection the process tree fell to 113.1 MiB resident and 225.6 MiB committed. This run shows a plateau during this workload. It does not establish all-day behaviour, including other workloads such as live sync. Forced collection is only a diagnostic and is excluded from the acceptance figures.

**Environment.** Windows 11 build 26300, Ryzen 9 7940HS, 16 logical CPUs, 63.2 GiB RAM, Edge WebView2 158.0.4370.45. Each launch used the installed executable, an empty fixture directory, and a dedicated WebView profile. Automation used a local debugging connection. The page was placed offline after startup. Peak counters were sampled every 200 ms and may miss shorter spikes. Settled readings followed a three-second pause. Screenshots were taken in run one. [Raw readings](measurements.json) · [Reproduction script](../tools/verify.py)

## Behaviour checks

The runs exercised cancel, fallback draft, time edit, double activation of Save, source links, reopening after restart, changing inbox density and pane width, disabling/removing/reinstalling the example action, and rejection of malformed capabilities and unsupported manifest versions. Frontend tests cover overlap lanes and date boundaries. Rust tests cover fixture seeding and preservation of plugin removal at restart. macOS and Linux remain unverified.

## Installed application

![Inbox with its linked event](inbox.png)

![Editing the appointment from the source email](editor.png)

![Appointment in Thursday’s overlap column](calendar.png)

