<script lang="ts">
  import { comboFrom, pretty } from "./keys";

  let { value, mac, label, onchange, oncapture }: {
    value: string;
    mac: boolean;
    label: string;
    onchange: (combo: string) => void;
    oncapture?: (capturing: boolean) => unknown;
  } = $props();
  let capturing = $state(false);

  function capture(on: boolean) {
    if (capturing === on) return;
    capturing = on;
    return oncapture?.(on);
  }

  async function keydown(e: KeyboardEvent) {
    if (!capturing) return;
    e.preventDefault();
    e.stopPropagation();
    const plain = !e.ctrlKey && !e.altKey && !e.shiftKey && !e.metaKey;
    if (e.code === "Escape" && plain) return void capture(false);
    const combo = comboFrom(e, mac);
    if (!combo) return;
    // The old trigger is restored before the new one is saved.
    await capture(false);
    onchange(combo);
  }
</script>

<button
  type="button"
  class={{ capturing }}
  aria-label="{label}: {value ? pretty(value, mac) : 'not set'}. Click to change."
  onclick={() => capture(true)}
  onblur={() => capture(false)}
  onkeydown={keydown}
>
  {capturing ? "Press a key…  (Esc to cancel)" : value ? pretty(value, mac) : "Click to set"}
</button>

<style>
  button { min-width: 11em; text-align: left; }
  .capturing { outline: 2px solid var(--accent); }
</style>
