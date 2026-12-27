<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import X from "@lucide/svelte/icons/x";
  import Icon from "./lib/Icon.svelte";
  import { BUBBLE, SIDE, hit, offset } from "./lib/geometry";
  import { usable, type Item } from "./lib/types";

  const HOLD_MS = 300;
  const mac = navigator.userAgent.includes("Mac");

  interface Opened { accent: string; hold: boolean; items: Item[] }
  let config = $state<Opened | null>(null);
  let path = $state<number[]>([]);
  let selected = $state(-1);
  let volume = $state("");

  // None of these are drawn.
  let start: { x: number; y: number } | null = null; // pointer position when this level appeared
  let armed = false; // the pointer has moved since then
  let holding = true; // the trigger is still down
  let used = false; // something was clicked or scrolled, so releasing the trigger shouldn't also choose

  const items = $derived.by(() => {
    let list: Item[] = config?.items ?? [];
    for (const i of path) {
      const action = list[i]?.action;
      list = action?.type === "folder" ? action.items : [];
    }
    return list;
  });
  const current = $derived(items[selected]);

  function enter(next: number[]) {
    path = next;
    selected = -1;
    start = null;
    armed = false;
  }

  function point(x: number, y: number) {
    if (!config) return;
    start ??= { x, y };
    // Ignore jitter until the pointer really moves. This matters when the ring opened
    // near a screen edge, where the pointer doesn't start in the middle.
    if (!armed && Math.hypot(x - start.x, y - start.y) < 6) return;
    armed = true;
    let next = hit(x, y, items.length, holding ? Infinity : SIDE / 2);
    if (next >= 0 && !usable(items[next], mac)) next = -1;
    if (next === selected) return;
    selected = next;
    if (items[next]?.action.type === "volume") {
      volume = "";
      invoke<string>("volume_text").then((t) => (volume = t));
    }
  }

  function back() {
    if (path.length) enter(path.slice(0, -1));
    else invoke("close_ring");
  }

  async function choose() {
    if (!current) return back();
    if (current.action.type === "folder") enter([...path, selected]);
    else if (current.action.type === "volume") volume = await invoke<string>("toggle_mute");
    else invoke("perform", { path: [...path, selected], stay: holding && !!config?.hold });
  }

  function wheel(e: WheelEvent) {
    if (current?.action.type !== "volume") return;
    used = true;
    const notches = Math.max(-3, Math.min(3, -e.deltaY / 100));
    invoke<string>("step_volume", { percent: notches * current.action.step }).then((t) => (volume = t));
  }

  function release({ pointer, held_ms }: { pointer: { x: number; y: number }; held_ms: number }) {
    if (!config || !holding) return;
    point(pointer.x, pointer.y);
    const hold = config.hold;
    if (used || (hold && current?.action.type === "volume")) {
      invoke("close_ring");
    } else if (current) {
      // Letting go on a folder opens it to click in, in either mode.
      holding = false;
      choose();
    } else if (hold || held_ms >= HOLD_MS) {
      invoke("close_ring");
    }
    holding = false;
    // Otherwise it was a tap: stay open for a click.
  }

  listen<Opened>("ring:open", (e) => {
    config = e.payload;
    holding = true;
    used = false;
    enter([]);
  });
  listen("ring:closed", () => (config = null));
  listen<{ x: number; y: number }>("ring:pointer", (e) => point(e.payload.x, e.payload.y));
  listen<Parameters<typeof release>[0]>("ring:release", (e) => release(e.payload));
</script>

<svelte:window
  onwheel={wheel}
  oncontextmenu={(e) => e.preventDefault()}
  onpointerdown={(e) => {
    e.preventDefault();
    if (!config) return;
    if (e.button === 2) return back();
    if (e.button !== 0) return;
    armed = true;
    used = holding;
    point(e.clientX - SIDE / 2, e.clientY - SIDE / 2);
    choose();
  }}
/>

{#if config}
  {#key path}
    <div class="ring" style:--accent={config.accent} style:--bubble="{BUBBLE}px">
      <div class="hub">
        {#if current}
          <strong>{current.label}</strong>
          {#if current.action.type === "volume"}<span>{volume}</span>{/if}
        {:else if path.length}
          <ArrowLeft size={20} />
        {:else}
          <X size={20} />
        {/if}
      </div>
      {#each items as item, i}
        <div
          class={["bubble", { selected: i === selected, unusable: !usable(item, mac) }]}
          style:left="{SIDE / 2 + offset(i, items.length).x}px"
          style:top="{SIDE / 2 + offset(i, items.length).y}px"
        >
          <Icon name={item.icon} />
        </div>
      {/each}
    </div>
  {/key}
{/if}

<style>
  :global(html, body) {
    margin: 0;
    overflow: hidden;
    background: transparent;
    user-select: none;
    cursor: default;
    font: 13px/1.3 "Segoe UI", system-ui, sans-serif;
  }
  .ring {
    position: fixed;
    inset: 0;
    animation: pop 130ms cubic-bezier(0.2, 0.9, 0.3, 1);
  }
  .hub, .bubble {
    position: absolute;
    display: grid;
    place-content: center;
    place-items: center;
    border-radius: 50%;
    translate: -50% -50%;
    color: #fff;
    background: rgb(30 31 35 / 0.95);
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.18), 0 3px 10px rgb(0 0 0 / 0.3);
  }
  .hub {
    left: 50%;
    top: 50%;
    width: 84px;
    height: 84px;
    box-sizing: border-box;
    padding: 8px;
    text-align: center;
    overflow-wrap: anywhere;
  }
  .hub strong { font-weight: 600; }
  .bubble {
    width: var(--bubble);
    height: var(--bubble);
    transition: scale 90ms, background 90ms;
  }
  .selected {
    scale: 1.14;
    color: #101114;
    background: var(--accent);
  }
  .unusable { color: rgb(255 255 255 / 0.3); }
  @keyframes pop {
    from { opacity: 0; transform: scale(0.75); }
  }
  @media (prefers-reduced-motion: reduce) {
    .ring { animation: none; }
    .bubble { transition: none; }
  }
</style>
