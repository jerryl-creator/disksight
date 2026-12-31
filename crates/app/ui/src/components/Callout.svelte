<script lang="ts">
  import type { Snippet } from 'svelte';
  import { RED } from '../lib/format';
  import Icon from './Icon.svelte';
  let { color = 'var(--accent)', icon, title, body = '', children }: { color?: string; icon: string; title: string; body?: string; children?: Snippet } = $props();
</script>

<div class="callout" role={color === RED ? 'alert' : undefined} style:--c={color}>
  <Icon name={icon} size={20} {color} />
  <div class="text">
    <strong>{title}</strong>
    {#if body}<span class="small">{body}</span>{/if}
  </div>
  {#if children}<div class="act">{@render children()}</div>{/if}
</div>

<style>
  .callout {
    display: flex;
    gap: 12px;
    align-items: center;
    border: 1px solid color-mix(in srgb, var(--c) 45%, transparent);
    background: color-mix(in srgb, var(--c) 9%, var(--card));
    border-radius: var(--radius);
    padding: 12px 14px;
    margin-bottom: 10px;
  }
  .text {
    flex: 1;
    display: flex;
    flex-direction: column;
  }
  .act {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  strong {
    color: color-mix(in srgb, var(--c) 60%, var(--text));
  }
  .small {
    white-space: pre-line;
  }
</style>
