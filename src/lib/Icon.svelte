<script lang="ts">
  import { ICONS } from "./icons";
  let { name, size = 24 }: { name: string; size?: number } = $props();
  const Known = $derived(Object.hasOwn(ICONS, name) ? ICONS[name] : null);
</script>

{#if Known}
  <Known {size} strokeWidth={1.9} aria-hidden="true" />
{:else}
  <!-- Anything that isn't an icon name is shown as is, so emoji work. -->
  <span style:font-size="{size * 0.9}px" aria-hidden="true">{[...name].slice(0, 2).join("")}</span>
{/if}

<style>
  span { line-height: 1; }
</style>
