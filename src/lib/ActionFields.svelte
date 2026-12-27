<script lang="ts">
  import ActionFields from "./ActionFields.svelte";
  import KeyInput from "./KeyInput.svelte";
  import { STEP_TYPES, blank, type Action } from "./types";

  // The fields for one action. Several-step actions nest this for each step.
  let { action = $bindable(), mac, onfolder }: { action: Action; mac: boolean; onfolder?: () => void } = $props();
  const steps = $derived(action.type === "steps" ? action.steps : []);
  const DIAL_KEYS = [["up", "Scroll up"], ["down", "Scroll down"]] as const;

  function moveStep(steps: Action[], from: number, by: number) {
    steps.splice(from + by, 0, ...steps.splice(from, 1));
  }
</script>

{#if action.type === "media"}
  <label>Control
    <select bind:value={action.command}>
      <option value="play-pause">Play / pause</option>
      <option value="next">Next track</option>
      <option value="previous">Previous track</option>
    </select>
  </label>
{:else if action.type === "volume"}
  <label>Change per scroll step (%) <input type="number" min="0.5" max="25" step="0.5" bind:value={action.step} /></label>
  <p class="hint">Point at the bubble and scroll. Clicking it mutes.</p>
{:else if action.type === "keys"}
  <div class="field">Shortcut
    <KeyInput label="Shortcut" value={action.keys} {mac} onchange={(k) => action.type === "keys" && (action.keys = k)} />
  </div>
  <label class="check">
    <input type="checkbox" checked={action.mac !== undefined} onchange={(e) => action.type === "keys" && (action.mac = e.currentTarget.checked ? action.keys : undefined)} />
    Use a different shortcut on Mac
  </label>
  {#if action.mac !== undefined}
    <label>Mac shortcut <input type="text" bind:value={action.mac} placeholder="Cmd+Shift+5" /></label>
  {:else}
    <p class="hint">Ctrl on Windows becomes ⌘ on Mac automatically.</p>
  {/if}
{:else if action.type === "dial"}
  {#each DIAL_KEYS as [key, name]}
    <div class="field">{name}
      <KeyInput label={name} value={action[key]} {mac} onchange={(k) => action.type === "dial" && (action[key] = k)} />
    </div>
  {/each}
  <div class="field">Click (optional)
    <div class="pair">
      <KeyInput label="Click" value={action.press ?? ""} {mac} onchange={(k) => action.type === "dial" && (action.press = k)} />
      {#if action.press}<button type="button" onclick={() => action.type === "dial" && (action.press = undefined)}>Clear</button>{/if}
    </div>
  </div>
  <label class="check">
    <input type="checkbox" checked={!!action.mac} onchange={(e) => action.type === "dial" && (action.mac = e.currentTarget.checked ? { up: action.up, down: action.down, press: action.press } : undefined)} />
    Use different shortcuts on Mac
  </label>
  {#if action.mac}
    <label>Mac scroll up <input type="text" bind:value={action.mac.up} /></label>
    <label>Mac scroll down <input type="text" bind:value={action.mac.down} /></label>
    <label>Mac click <input type="text" value={action.mac.press ?? ""} oninput={(e) => action.type === "dial" && action.mac && (action.mac.press = e.currentTarget.value || undefined)} /></label>
  {/if}
  <p class="hint">Point at the bubble and scroll. Each step presses the shortcut once.</p>
{:else if action.type === "open"}
  <label>On Windows <input type="text" bind:value={action.windows} placeholder="notepad.exe, a file path or https://…" /></label>
  <label>On Mac <input type="text" bind:value={action.mac} placeholder="Safari, /path/to/file or https://…" /></label>
  <p class="hint">Leave one empty to grey this out on that system.</p>
{:else if action.type === "text"}
  <label>Text <textarea rows="3" maxlength="2000" bind:value={action.text}></textarea></label>
  <p class="hint">Saved as plain text, so don't use this for passwords.</p>
{:else if action.type === "wait"}
  <label>Milliseconds <input type="number" min="0" max="10000" step="50" bind:value={action.ms} /></label>
{:else if action.type === "folder"}
  <button type="button" onclick={onfolder}>Edit the {action.items.length} inside</button>
{:else if action.type === "steps"}
  <ol>
    {#each steps as step, i (step)}
      <li>
        <div class="pair">
          <select aria-label="Step {i + 1}" value={step.type} onchange={(e) => (steps[i] = blank(e.currentTarget.value as Action["type"]))}>
            {#each Object.entries(STEP_TYPES) as [type, name]}<option value={type}>{name}</option>{/each}
          </select>
          <button type="button" aria-label="Move step {i + 1} up" disabled={i === 0} onclick={() => moveStep(steps, i, -1)}>↑</button>
          <button type="button" aria-label="Move step {i + 1} down" disabled={i === steps.length - 1} onclick={() => moveStep(steps, i, 1)}>↓</button>
          <button type="button" aria-label="Remove step {i + 1}" disabled={steps.length === 1} onclick={() => steps.splice(i, 1)}>×</button>
        </div>
        <ActionFields bind:action={steps[i]} {mac} />
      </li>
    {/each}
  </ol>
  <button type="button" disabled={steps.length >= 20} onclick={() => steps.push(blank("keys"))}>+ Add step</button>
  <p class="hint">Add a wait after opening an app, so it has time to appear.</p>
{/if}

<style>
  .pair { display: flex; gap: 6px; }
  .pair select { flex: 1; min-width: 0; }
  ol { margin: 0; padding: 0; list-style: none; display: grid; gap: 10px; }
  li { display: grid; gap: 10px; padding: 10px; border: 1px solid var(--line); border-radius: 8px; }
</style>
