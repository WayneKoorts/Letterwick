<script lang="ts">
  import { onMount, tick } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import DOMPurify from "dompurify";
  import {
    shift,
    monday,
    clock,
    minutes,
    lanes,
    type Appointment,
  } from "$lib/calendar";
  import Icon from "$lib/Icon.svelte";
  import "./letterwick.css";
  type Summary = { id: number; sender: string; subject: string };
  type Plugin = { id: string; label: string; enabled: boolean };
  type Suggestion = Pick<Appointment, "day" | "start" | "finish" | "place">;
  let suggestion: Suggestion | null = null;
  let page = "Inbox",
    folder = "Inbox",
    query = "",
    rows: Summary[] = [],
    selected: Summary | undefined,
    content = "",
    events: Appointment[] = [],
    plugins: Plugin[] = [],
    prefs = { compact: false, nav: 180, list: 330 };
  let day = "2026-12-03",
    week = monday(day),
    highlight = 0,
    draft: Appointment | null = null,
    start = "",
    finish = "",
    busy = false,
    error = "",
    generation = 0,
    bodyVersion = 0;
  let dialog: HTMLDialogElement,
    more = true;
  $: linked = events.find((e) => e.source === selected?.id);
  $: days = Array.from({ length: 5 }, (_, i) => shift(week, i));
  $: visibleEvents = events.filter((e) => days.includes(e.day) && e.start >= 0);
  $: low =
    Math.floor(Math.min(540, ...visibleEvents.map((e) => e.start)) / 60) * 60;
  $: high =
    Math.ceil(Math.max(1020, ...visibleEvents.map((e) => e.finish)) / 60) * 60;
  const label = (d: string, options: Intl.DateTimeFormatOptions) =>
    new Date(d + "T12:00:00Z").toLocaleDateString("en-NZ", {
      ...options,
      timeZone: "UTC",
    });
  function fail(e: unknown) {
    error = String(e);
  }
  async function refresh(first = false) {
    const s = await invoke<{
      events: Appointment[];
      plugins: Plugin[];
      prefs: string;
    }>("snapshot");
    events = s.events;
    plugins = s.plugins;
    if (first && s.prefs) prefs = JSON.parse(s.prefs);
  }
  async function choose(m: Summary | undefined) {
    const v = ++bodyVersion;
    selected = m;
    content = "";
    suggestion = null;
    if (m) {
      const text = await invoke<{
        text: string;
        suggestion: Suggestion | null;
      }>("body", { id: m.id });
      if (v === bodyVersion) {
        content = text.text;
        suggestion = text.suggestion;
      }
    }
  }
  async function load(append = false) {
    const v = ++generation;
    const next = await invoke<Summary[]>("mailbox", {
      folder,
      query,
      offset: append ? rows.length : 0,
    });
    if (v !== generation) return;
    rows = append ? [...rows, ...next] : next;
    more = next.length === 50;
    if (!append) await choose(rows[0]);
  }
  async function pref() {
    await invoke("preferences", { value: JSON.stringify(prefs) });
  }
  async function edit(e: Appointment) {
    draft = { ...e };
    start = clock(Math.max(e.start, 0));
    finish = clock(Math.max(e.finish, 0));
    await tick();
    dialog.showModal();
  }
  function newEvent() {
    if (!selected) return;
    edit({
      id: null,
      source: selected.id,
      title: selected.subject,
      day: suggestion?.day ?? day,
      start: suggestion?.start ?? 540,
      finish: suggestion?.finish ?? 600,
      place: suggestion?.place ?? "",
    });
  }
  function openEvent(e: Appointment) {
    week = monday(e.day);
    day = e.day;
    highlight = e.id!;
    page = "Calendar";
  }
  async function commit() {
    if (!draft || busy) return;
    busy = true;
    try {
      const e = {
        ...draft,
        start: draft.start < 0 ? -1 : minutes(start),
        finish: draft.start < 0 ? -1 : minutes(finish),
      };
      if (![1, 2, 3, 4, 5].includes(new Date(e.day + "T12:00:00Z").getUTCDay()))
        throw "Choose a weekday for the workweek calendar";
      const id = await invoke<number>("save", { event: e });
      await refresh();
      dialog.close();
      draft = null;
      openEvent({ ...e, id });
    } catch (e) {
      fail(e);
    } finally {
      busy = false;
    }
  }
  async function action(operation: string, value: string) {
    try {
      await invoke("plugin", { operation, value });
      await refresh();
    } catch (e) {
      fail(e);
    }
  }
  function resize(e: PointerEvent, key: "nav" | "list") {
    const x = e.clientX,
      initial = prefs[key];
    function move(ev: PointerEvent) {
      prefs = {
        ...prefs,
        [key]: Math.max(130, Math.min(490, initial + ev.clientX - x)),
      };
    }
    function end() {
      window.removeEventListener("pointermove", move);
      pref().catch(fail);
    }
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", end, { once: true });
  }
  function safeHtml(raw: string) {
    return DOMPurify.sanitize(raw, {
      ALLOWED_TAGS: ["h2", "p", "img", "strong", "em", "br"],
      ALLOWED_ATTR: ["src", "alt"],
    }).replace(/src="(?!data:image\/)[^"]*"/gi, "");
  }
  onMount(() => {
    refresh(true)
      .then(() => load())
      .catch(fail);
  });
</script>

<svelte:head><title>Letterwick</title></svelte:head>
<main
  style={"--nav:" + prefs.nav + "px;--list:" + prefs.list + "px"}
  class:compact={prefs.compact}
>
  <aside>
    <h1><Icon name="letter" />Letterwick</h1>
    <small>MAILBOX</small>{#each ["Inbox", "Archive"] as f}<button
        class:active={page === "Inbox" && folder === f}
        onclick={() => {
          page = "Inbox";
          if (folder !== f) {
            folder = f;
            query = "";
            load().catch(fail);
          }
        }}
      >
        <Icon name={f === "Inbox" ? "inbox" : "archive"} />{f}
      </button>{/each}
    <hr />
    <button
      class:active={page === "Calendar"}
      onclick={() => (page = "Calendar")}
    >
      <Icon name="calendar" />Calendar
    </button>
    <footer>
      <button class:active={page === "Preferences"} onclick={() => (page = "Preferences")}><Icon name="settings" />Preferences</button><span class="account"><b>WK</b> Wayne Koorts</span>
    </footer>
    <button
      class="resize"
      aria-label="Resize sidebar"
      onpointerdown={(e) => resize(e, "nav")}
    ></button>
  </aside>
  <section class="mail" hidden={page !== "Inbox"}>
    <section class="list">
      <header>
        <h2>{folder}</h2>
        <div class="search"><Icon name="search" /><input
          placeholder="Search mail"
          aria-label="Search mail"
          bind:value={query}
          oninput={() => load().catch(fail)}
        /></div>
      </header>
      <div class="scroll">
        {#each rows as m}<button
            class:current={selected?.id === m.id}
            onclick={() => choose(m).catch(fail)}
          >
            <strong>{m.sender}</strong><span>{m.subject}</span>
          </button>{/each}{#if more}<button
            onclick={() => load(true).catch(fail)}
          >
            Load more
          </button>{/if}{#if !rows.length}<p>No messages</p>{/if}
      </div>
      <button
        class="resize"
        aria-label="Resize message list"
        onpointerdown={(e) => resize(e, "list")}
      ></button>
    </section>
    <article>
      {#if selected}<div class="reader-toolbar">
          {#if linked}<button onclick={() => linked && openEvent(linked)}>
              <Icon name="calendar" />Open event
            </button>{:else}{#each plugins.filter((p) => p.enabled) as p}<button
                onclick={newEvent}
              >
                <Icon name="calendar" />{p.label}
              </button>{/each}{/if}
        </div>
        <div class="letter"><h2>{selected.subject}</h2>
        <div class="by"><span class="avatar" aria-hidden="true">{selected.sender.split(" ").map(part=>part[0]).join("")}</span><b>{selected.sender}</b><small>To Wayne</small></div>
        {#if selected.id === 3}<iframe
            title="Newsletter"
            sandbox=""
            srcdoc={'<meta http-equiv="Content-Security-Policy" content="default-src &apos;none&apos;; img-src data:">' +
              safeHtml(content)}
          ></iframe>{:else}<p class="body">{content}</p>{/if}{#if linked}<button
            class="card"
            onclick={() => linked && openEvent(linked)}
          >
            <span class="date-leaf"><small>{label(linked.day, { month: "short" })}</small><b>{label(linked.day, { day: "numeric" })}</b></span>
            <span><strong>{linked.title}</strong><small>{label(linked.day, { weekday: "short", day: "numeric", month: "short", year: "numeric" })} · {linked.start < 0 ? "All day" : clock(linked.start) + "–" + clock(linked.finish)}{linked.place ? " · " + linked.place : ""}</small></span>
          </button>{/if}</div>{/if}
    </article>
  </section>
  {#if page === "Calendar"}<section class="calendar">
      <header>
        <h2>{label(shift(week, 3), { month: "long", year: "numeric" })}</h2>
        <div class="week-nav"><button aria-label="Previous week"
          onclick={() => {
            week = shift(week, -7);
            day = week;
          }}
        >
          ‹
        </button><button aria-label="Next week"
          onclick={() => {
            week = shift(week, 7);
            day = week;
          }}
        >
          ›
        </button></div><button onclick={() => (page = "Inbox")}><Icon name="back" />Back to email</button>
      </header>
      <div class="grid">
        <div>
          <div class="head"></div>
          <div class="allday">All day</div>
          {#each Array((high - low) / 60) as _, i}<small class="hour">
              {clock(low + i * 60)}
            </small>{/each}
        </div>
        {#each days as d}<div>
            <button
              class="head"
              class:current={day === d}
              onclick={() => (day = d)}
            >
              <small>{label(d, { weekday: "short" })}</small><strong>{label(d, { day: "numeric" })}</strong>
            </button>
            <div class="allday">
              {#each events.filter((e) => e.day === d && e.start < 0) as e}<button
                  onclick={() => edit(e)}
                >
                  {e.title}
                </button>{/each}
            </div>
            <div
              class="column"
              style={"height:" + ((high - low) / 60) * 72 + "px"}
            >
              {#each lanes(events.filter((e) => e.day === d)) as slot}<button
                  class="event"
                  title={slot.event.title+" · "+clock(slot.event.start)+"–"+clock(slot.event.finish)}
                  class:chosen={slot.event.id === highlight}
                  style={"top:" +
                    (slot.event.start - low) * 1.2 +
                    "px;height:" +
                    (slot.event.finish - slot.event.start) * 1.2 +
                    "px;left:" +
                    (100 * slot.lane) / slot.count +
                    "%;width:" +
                    100 / slot.count +
                    "%;--tone:" +
                    ["#dce7df", "#e8dfcd", "#e6dedf"][
                      Math.abs(slot.event.id ?? 0) % 3
                    ]}
                  onclick={() => edit(slot.event)}
                >
                  <strong>{slot.event.title}</strong><small>
                    {clock(slot.event.start)}–{clock(slot.event.finish)}
                  </small>
                </button>{/each}
            </div>
          </div>{/each}
      </div>
    </section>{/if}
  {#if page === "Preferences"}<article class="preferences">
      <h2>Preferences</h2><h3>Appearance</h3>
      <label>
        Compact inbox<input
          type="checkbox"
          bind:checked={prefs.compact}
          onchange={() => pref().catch(fail)}
        />
      </label>{#each ["nav", "list"] as key}<label>
          {key === "nav" ? "Sidebar" : "Message list"} width
          <input
            type="range"
            min="130"
            max="490"
            value={prefs[key as "nav" | "list"]}
            oninput={(e) => {
              prefs = { ...prefs, [key]: Number(e.currentTarget.value) };
              pref().catch(fail);
            }}
          />
        </label>{/each}
      <h3>Message actions</h3>
      {#each plugins as p}<div class="tools">
          {p.label}<button onclick={() => action("toggle", p.id)}>
            {p.enabled ? "Disable" : "Enable"}
          </button><button onclick={() => action("remove", p.id)}>
            Remove
          </button>
        </div>{/each}<label>
        Install action manifest<input
          type="file"
          accept=".json"
          onchange={async (e) => {
            const el = e.currentTarget;
            const f = el.files?.[0];
            if (f) await action("install", await f.text());
            el.value = "";
          }}
        />
      </label>
    </article>{/if}
</main>
<dialog aria-labelledby="editor-title" bind:this={dialog} onclose={() => (draft = null)}>
  {#if draft}<form
      onsubmit={(e) => {
        e.preventDefault();
        commit();
      }}
    >
      <h2 id="editor-title">{draft.id ? "Edit event" : "New event"}</h2>
      <label>Title<input required bind:value={draft.title} /></label><label>
        Date<input required type="date" bind:value={draft.day} />
      </label>{#if draft.start >= 0}<div class="time-pair"><label>
          Start<input required type="time" bind:value={start} />
        </label><label>
          End<input required type="time" bind:value={finish} />
        </label></div>{/if}<label>Location<input bind:value={draft.place} /></label>
      <div class="tools">
        <button type="button" onclick={() => dialog.close()}>
          Cancel
        </button><button class="primary" disabled={busy}>Save event</button>
      </div>
      {#if error}<p role="alert">{error}</p>{/if}
    </form>{/if}
</dialog>
{#if error}<div class="error" role="alert">
    {error} <button onclick={() => (error = "")}>Dismiss</button>
  </div>{/if}
