<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import Icon from "./lib/Icon.svelte";
  import { ICONS } from "./lib/icons";
  import ActionFields from "./lib/ActionFields.svelte";
  import { APP_RINGS, LIBRARY } from "./lib/library";
  import KeyInput from "./lib/KeyInput.svelte";
  import { BUBBLE, SIDE, offset } from "./lib/geometry";
  import {
    BUBBLE_TYPES, MAX_ITEMS, addItems, addProfiles, appKey, blank, usable,
    type Action, type Config, type Item, type Profile,
  } from "./lib/types";

  interface Status { config: Config; mac: boolean; can_press_keys: boolean; autostart: boolean; problem: string | null }
  interface Import { name: string; config: Config; launches: string[] }

  let config = $state<Config | null>(null);
  let mac = $state(false);
  let allowed = $state(true); // whether macOS lets the app press keys
  let autostart = $state(false);
  let profile = $state(-1); // which app's ring is being edited, or -1 for the main one
  let picking = $state<string[] | null>(null); // running apps, while choosing one to add
  let folders = $state<number[]>([]); // folders entered, outermost first
  let selected = $state(0);
  let dragging = $state<number | Item | null>(null); // a bubble's position, or a library action
  let tab = $state<"edit" | "library">("edit");
  let problem = $state("");
  let notice = $state("");
  let incoming = $state<Import | null>(null);
  let takeTrigger = $state(false);
  let saved = ""; // what the backend has, as JSON

  const appRing = $derived(config?.profiles?.[profile]);
  const items = $derived.by(() => {
    let list: Item[] = appRing?.items ?? config?.items ?? [];
    for (const i of folders) {
      const action = list[i]?.action;
      if (action?.type === "folder") list = action.items;
    }
    return list;
  });
  const item = $derived(items[selected] as Item | undefined);
  const merged = $derived(
    config && incoming ? addItems(config.items, incoming.config.items, "Imported") : null,
  );

  invoke<Status>("get_status").then((s) => {
    saved = JSON.stringify(s.config);
    config = s.config;
    mac = s.mac;
    allowed = s.can_press_keys;
    autostart = s.autostart;
    problem = s.problem ?? "";
  });

  // Clears the permission notice once the user has allowed the app in System Settings.
  $effect(() => {
    if (allowed) return;
    const timer = setInterval(async () => (allowed = await invoke<boolean>("can_press_keys")), 1000);
    return () => clearInterval(timer);
  });

  // Saves shortly after the last edit.
  $effect(() => {
    if (!config) return;
    const text = JSON.stringify(config);
    if (text === saved) return;
    const timer = setTimeout(async () => {
      const before = saved ? (JSON.parse(saved) as Config).trigger : "";
      try {
        await invoke("save_config", { config: JSON.parse(text) });
        saved = text;
        problem = "";
      } catch (e) {
        problem = `Not saved. ${e}`;
        // A refused trigger goes back to the one still in use.
        if (config && before && config.trigger !== before) config.trigger = before;
      }
    }, 300);
    return () => clearTimeout(timer);
  });

  function show(index: number) {
    profile = index;
    folders = [];
    selected = 0;
    picking = null;
  }
  const pickApp = () => attempt(async () => (picking = await invoke<string[]>("running_apps")));
  function addApp(app: string) {
    if (!config) return;
    const name = app.replace(/\.exe$/i, "");
    // Starts as a copy of the main ring, so there's something to adjust.
    addRing({ name, [mac ? "mac" : "windows"]: app, items: config.items });
  }
  function addRing(ring: Profile) {
    if (!config) return;
    config.profiles = [...(config.profiles ?? []), $state.snapshot(ring)];
    show(config.profiles.length - 1);
  }
  const key = $derived(mac ? "mac" : "windows");
  const taken = (app?: string) => !!config?.profiles?.some((p) => appKey(p[key]) === appKey(app));
  const ready = $derived(APP_RINGS.filter((r) => r[key] && !taken(r[key])));

  /** Puts a library action on an existing bubble, or on a new one. */
  function place(from: Item, at: number) {
    const copy = $state.snapshot(from);
    if (at < items.length) items[at] = copy;
    else if (items.length < MAX_ITEMS) items.push(copy);
    else return;
    selected = Math.min(at, items.length - 1);
  }
  function drop(e: DragEvent, at: number) {
    e.preventDefault();
    if (typeof dragging === "number") {
      if (at < items.length) move(dragging, at);
    } else if (dragging) place(dragging, at);
    dragging = null;
  }
  function removeApp() {
    config?.profiles?.splice(profile, 1);
    show(-1);
  }

  function add() {
    items.push({ label: "New", icon: "star", action: blank("media") });
    selected = items.length - 1;
  }
  function remove() {
    items.splice(selected, 1);
    selected = Math.min(selected, items.length - 1);
  }
  function move(from: number, to: number) {
    const target = (to + items.length) % items.length;
    items.splice(target, 0, ...items.splice(from, 1));
    selected = target;
  }

  async function attempt(work: () => Promise<unknown>) {
    notice = "";
    try {
      await work();
    } catch (e) {
      problem = String(e);
    }
  }
  const exportConfig = () =>
    attempt(async () => {
      if (await invoke<boolean>("export_config")) notice = "Exported.";
    });
  const importConfig = () =>
    attempt(async () => {
      incoming = await invoke<Import | null>("pick_import");
      takeTrigger = false;
    });
  function applyImport(mode: "replace" | "add") {
    if (!config || !incoming) return;
    const from = incoming.config;
    if (mode === "replace") {
      config.items = from.items;
      config.profiles = from.profiles ?? [];
      config.accent = from.accent;
    } else if (merged) {
      config.items = merged;
      config.profiles = addProfiles(config.profiles ?? [], from.profiles ?? []);
    }
    if (takeTrigger) config.trigger = from.trigger;
    show(-1);
    notice = `Imported ${incoming.name}.`;
    incoming = null;
  }
  const setAutostart = (enabled: boolean) =>
    attempt(async () => {
      await invoke("set_autostart", { enabled });
      autostart = enabled;
    });
</script>

{#if config}
  <main style:--accent={config.accent}>
    {#if !allowed}
      <div class="permission" role="alert">
        <p>
          <strong>Let Open Ring press keys for you</strong><br />
          Shortcuts, typed text and media buttons won't work until you turn on Open Ring under Accessibility in
          System Settings. If it's already on, remove it from the list with the − button, then choose Allow again.
        </p>
        <button type="button" class="primary" onclick={() => attempt(() => invoke("ask_for_keyboard"))}>Allow…</button>
      </div>
    {/if}
    <section class="preview">
      <div class="row">
        <select aria-label="Ring to edit" value={profile} onchange={(e) => show(Number(e.currentTarget.value))}>
          <option value={-1}>All other apps</option>
          {#each config.profiles ?? [] as p, i}<option value={i}>{p.name || "Unnamed app"}</option>{/each}
        </select>
        <button type="button" onclick={pickApp}>+ Add app</button>
      </div>
      <nav>
        <button type="button" class="link" disabled={!folders.length} onclick={() => { selected = folders.at(-1) ?? 0; folders = folders.slice(0, -1); }}>
          {folders.length ? "← Back to the ring" : appRing ? `Ring in ${appRing.name}` : "Your ring"}
        </button>
        <span>{items.length} of {MAX_ITEMS}</span>
      </nav>
      <div class="ring" style:width="{SIDE}px" style:height="{SIDE}px">
        {#each items as it, i (it)}
          <button
            type="button"
            class={["bubble", { selected: i === selected, unusable: !usable(it, mac) }]}
            aria-label={it.label || "Unnamed bubble"}
            aria-pressed={i === selected}
            title={it.label}
            style:width="{BUBBLE}px"
            style:height="{BUBBLE}px"
            style:left="{SIDE / 2 + offset(i, items.length).x}px"
            style:top="{SIDE / 2 + offset(i, items.length).y}px"
            draggable="true"
            ondragstart={(e) => { e.dataTransfer?.setData("text/plain", it.label); dragging = i; selected = i; }}
            ondragover={(e) => e.preventDefault()}
            ondrop={(e) => drop(e, i)}
            onclick={() => (selected = i)}
          >
            <Icon name={it.icon} />
          </button>
        {/each}
        <button type="button" class="add" onclick={add} ondragover={(e) => e.preventDefault()} ondrop={(e) => drop(e, items.length)} disabled={items.length >= MAX_ITEMS}>+ Add</button>
      </div>
      <p class="hint">Drag bubbles to rearrange them.</p>

      <label class="row">Open with
        <KeyInput
          label="Key that opens the ring"
          value={config.trigger}
          {mac}
          oncapture={(on) => attempt(() => invoke("pause_trigger", { paused: on }))}
          onchange={(k) => config && (config.trigger = k)}
        />
      </label>
      <label class="row">Only show while held
        <input type="checkbox" bind:checked={config.hold} />
      </label>
      <p class="hint left">
        {config.hold
          ? "Hold the key to keep the ring up. Click as often as you like, or let go on a bubble to use it."
          : "Tap the key to leave the ring open, or hold it and let go on a bubble."}
      </p>
      <label class="row">Reverse dials
        <input type="checkbox" bind:checked={config.reverse_dials} />
      </label>
      <label class="row">Highlight <input type="color" bind:value={config.accent} /></label>
      <label class="row">Start at login
        <input type="checkbox" checked={autostart} onchange={(e) => setAutostart(e.currentTarget.checked)} />
      </label>
    </section>

    <section class="editor">
      {#if incoming}
        <h2>Import {incoming.name}</h2>
        <ul>
          {#each incoming.config.items as it}<li><Icon name={it.icon} size={18} /> {it.label}</li>{/each}
        </ul>
        {#if incoming.launches.length}
          <div class="warning">
            <strong>This ring can open or type these. Only import it if you trust them:</strong>
            <ul>{#each incoming.launches as l}<li>{l}</li>{/each}</ul>
          </div>
        {/if}
        {#if incoming.config.profiles?.length}
          <p>Also has rings for {incoming.config.profiles.map((p) => p.name).join(", ")}.</p>
        {/if}
        <label class="check"><input type="checkbox" bind:checked={takeTrigger} /> Also use its key ({incoming.config.trigger})</label>
        <div class="buttons">
          <button type="button" class="primary" onclick={() => applyImport("replace")}>Replace my ring</button>
          <button type="button" disabled={!merged} onclick={() => applyImport("add")}>Add to my ring</button>
          <button type="button" onclick={() => (incoming = null)}>Cancel</button>
        </div>
        {#if !merged}<p class="hint">Your ring is full. Remove a bubble to add these.</p>{/if}
      {:else if picking}
        <h2>Add a ring for an app</h2>
        {#if ready.length}
          <h3>Ready-made rings</h3>
          <div class="chips">
            {#each ready as ring}<button type="button" onclick={() => addRing(ring)}>{ring.name}</button>{/each}
          </div>
        {/if}
        <h3>Apps open now</h3>
        <p class="hint">These start as a copy of your main ring.</p>
        <div class="chips">
          {#each picking.filter((a) => !taken(a)) as app}<button type="button" onclick={() => addApp(app)}>{app}</button>{/each}
        </div>
        <div class="buttons">
          <button type="button" onclick={() => (picking = null)}>Cancel</button>
        </div>
      {:else}
        <div class="tabs" role="tablist">
          <button type="button" role="tab" aria-selected={tab === "edit"} onclick={() => (tab = "edit")}>Edit bubble</button>
          <button type="button" role="tab" aria-selected={tab === "library"} onclick={() => (tab = "library")}>Actions</button>
        </div>
      {#if tab === "library"}
        <p class="hint">Drag an action onto a bubble, or click one to replace the selected bubble. Drop it on "+ Add" for a new bubble.</p>
        {#each Object.entries(LIBRARY) as [group, actions]}
          <h3>{group}</h3>
          <div class="chips">
            {#each actions as a}
              <button
                type="button"
                draggable="true"
                ondragstart={(e) => { e.dataTransfer?.setData("text/plain", a.label); dragging = a; }}
                onclick={() => place(a, selected)}
              ><Icon name={a.icon} size={16} /> {a.label}</button>
            {/each}
          </div>
        {/each}
      {:else if item}
        {#if appRing && !folders.length}
          <details>
            <summary>App settings for {appRing.name}</summary>
            <label>Name <input type="text" maxlength="40" bind:value={appRing.name} /></label>
            <label>Windows program <input type="text" bind:value={appRing.windows} placeholder="Photoshop.exe" /></label>
            <label>Mac app name <input type="text" bind:value={appRing.mac} placeholder="Adobe Photoshop" /></label>
            <button type="button" class="danger" onclick={removeApp}>Remove this app's ring</button>
          </details>
        {/if}
        <label>Name <input type="text" maxlength="40" bind:value={item.label} /></label>
        <label>Action
          <select value={item.action.type} onchange={(e) => item && (item.action = blank(e.currentTarget.value as Action["type"]))}>
            {#each Object.entries(BUBBLE_TYPES) as [type, name]}<option value={type}>{name}</option>{/each}
          </select>
        </label>

        <ActionFields
          bind:action={item.action}
          {mac}
          onfolder={() => { folders = [...folders, selected]; selected = 0; }}
        />

        <div class="field">Icon
          <div class="icons">
            {#each Object.keys(ICONS) as name}
              <button type="button" class={{ selected: item.icon === name }} aria-label={name} title={name} onclick={() => item && (item.icon = name)}>
                <Icon {name} size={18} />
              </button>
            {/each}
          </div>
        </div>
        <label>Or an emoji
          <input type="text" maxlength="8" value={Object.hasOwn(ICONS, item.icon) ? "" : item.icon} oninput={(e) => item && e.currentTarget.value.trim() && (item.icon = e.currentTarget.value.trim())} />
        </label>
        <div class="buttons">
          <button type="button" onclick={() => move(selected, selected - 1)}>Move back</button>
          <button type="button" onclick={() => move(selected, selected + 1)}>Move forward</button>
          <button type="button" class="danger" disabled={items.length <= 1} onclick={remove}>Remove</button>
        </div>
      {/if}
      {/if}
    </section>

    <footer>
      <p role="status" class={{ problem: !!problem }}>{problem || notice || "Changes save automatically."}</p>
      <button type="button" onclick={importConfig}>Import…</button>
      <button type="button" onclick={exportConfig} disabled={!!problem}>Export…</button>
    </footer>
  </main>
{/if}

<style>
  :global(:root) {
    color-scheme: light dark;
    --line: light-dark(#d9dbe0, #3a3c43);
    --panel: light-dark(#fff, #26272c);
    --muted: light-dark(#5d616b, #a2a6b0);
    font: 14px/1.45 "Segoe UI", system-ui, sans-serif;
  }
  :global(body) { margin: 0; background: light-dark(#f4f5f7, #1b1c20); }
  :global(button, input, select, textarea) { font: inherit; }
  :global(button, select, input[type="text"], input[type="number"], textarea) {
    padding: 6px 12px;
    border: 1px solid var(--line);
    border-radius: 7px;
    background: var(--panel);
    color: inherit;
  }
  :global(button:hover:not(:disabled)) { border-color: var(--muted); }
  :global(button:disabled) { opacity: 0.5; }
  :global(:focus-visible) { outline: 2px solid var(--accent); outline-offset: 2px; }

  main { display: grid; grid-template: auto minmax(0, 1fr) auto / auto 1fr; height: 100vh; }
  .permission { grid-column: 1 / -1; display: flex; gap: 16px; align-items: center; padding: 12px 24px; border-bottom: 1px solid var(--line); background: var(--panel); }
  .permission p { margin: 0 auto 0 0; }
  section { grid-row: 2; padding: 20px 24px; overflow-y: auto; }
  .preview { width: 360px; overflow-x: hidden; scrollbar-gutter: stable; border-right: 1px solid var(--line); }
  nav, .row { display: flex; justify-content: space-between; align-items: center; }
  nav span, .editor :global(.hint), .hint { color: var(--muted); }
  .link { border: 0; background: none; padding: 0; font-weight: 600; }
  .link:disabled { opacity: 1; }
  .editor :global(.hint), .hint { margin: 0; font-size: 13px; }
  .preview .hint { text-align: center; margin-bottom: 14px; }
  .preview .left { text-align: left; margin: 0 0 6px; }
  .row { padding: 7px 0; }

  .ring { position: relative; }
  .bubble {
    position: absolute;
    translate: -50% -50%;
    display: grid;
    place-content: center;
    padding: 0;
    border-radius: 50%;
    border-color: transparent;
    background: #1e1f23;
    color: #fff;
    box-shadow: 0 0 0 1px var(--line);
  }
  .bubble.selected { background: var(--accent); color: #101114; }
  .unusable:not(.selected) { color: #777; }
  .add { position: absolute; left: 50%; top: 50%; translate: -50% -50%; }

  .editor { display: flex; flex-direction: column; gap: 14px; }
  h2 { margin: 0; font-size: 17px; }
  .editor :global(label:not(.check)), .editor :global(.field) { display: grid; gap: 5px; }
  .preview select { min-width: 0; flex: 1; margin-right: 8px; }
  h3 { margin: 4px 0 -6px; font-size: 14px; }
  .chips { display: flex; flex-wrap: wrap; gap: 6px; }
  .chips button { display: flex; gap: 6px; align-items: center; }
  .tabs { display: flex; gap: 18px; border-bottom: 1px solid var(--line); }
  .tabs button { padding: 4px 0 8px; border: 0; border-bottom: 2px solid transparent; border-radius: 0; background: none; font-weight: 600; color: var(--muted); }
  .tabs [aria-selected="true"] { color: inherit; border-color: var(--accent); }
  details { padding: 10px 12px; border: 1px solid var(--line); border-radius: 8px; }
  details[open] summary { margin-bottom: 10px; }
  details label { margin-bottom: 10px; }
  .editor :global(.check) { display: flex; gap: 8px; align-items: center; }
  .icons { display: grid; grid-template-columns: repeat(auto-fill, 36px); gap: 4px; }
  .icons button { display: grid; place-content: center; width: 36px; height: 36px; padding: 0; }
  .icons .selected { background: var(--accent); color: #101114; }
  .buttons { display: flex; flex-wrap: wrap; gap: 8px; }
  .primary { background: var(--accent); color: #101114; border-color: transparent; }
  .danger { margin-left: auto; color: light-dark(#b3261e, #ff8a80); }
  ul { margin: 6px 0 0; padding-left: 18px; }
  .editor > ul { list-style: none; padding: 0; display: grid; gap: 6px; }
  .editor > ul li { display: flex; gap: 8px; align-items: center; }
  .warning { padding: 12px; border: 1px solid #d99a1c; border-radius: 8px; overflow-wrap: anywhere; }

  footer { grid-row: 3; grid-column: 1 / -1; display: flex; gap: 8px; align-items: center; padding: 10px 24px; border-top: 1px solid var(--line); }
  footer p { margin: 0 auto 0 0; color: var(--muted); }
  footer .problem { color: light-dark(#b3261e, #ff8a80); }
</style>
