<script lang="ts">
  // A centred dialog over a dimmed window; Escape or the backdrop closes it.
  // Bits UI keeps the keyboard focus inside and gives it back afterwards. It
  // focuses the first control, so put Cancel before a button that changes a
  // disk.
  import type { Snippet } from 'svelte';
  import { Dialog } from 'bits-ui';
  import Icon from './Icon.svelte';

  interface Props {
    title: string;
    icon?: string;
    color?: string;
    onclose: () => void;
    width?: number;
    children: Snippet;
  }
  let { title, icon, color, onclose, width = 620, children }: Props = $props();
</script>

<!-- The page decides when it is gone: onclose may refuse while work runs. -->
<Dialog.Root bind:open={() => true, (v) => !v && onclose()}>
  <Dialog.Portal>
    <Dialog.Overlay>
      {#snippet child({ props })}<div {...props} class="back"></div>{/snippet}
    </Dialog.Overlay>
    <!-- Answering a corner message doesn't close the dialog. -->
    <Dialog.Content onInteractOutside={(e) => (e.target as Element | null)?.closest?.('[data-sonner-toaster]') && e.preventDefault()}>
      {#snippet child({ props })}
        <div {...props} class="dialog card" style:width="{width}px">
          <Dialog.Title level={2}>
            {#snippet child({ props })}
              <h2 {...props}>{#if icon}<Icon name={icon} size={20} {color} />{/if}{title}</h2>
            {/snippet}
          </Dialog.Title>
          {@render children()}
        </div>
      {/snippet}
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>

<style>
  .back {
    position: fixed;
    inset: 0;
    z-index: 40;
    background: rgb(0 0 0 / 0.55);
    backdrop-filter: blur(3px);
    animation: fade 0.15s;
  }
  .dialog {
    position: fixed;
    inset: 0;
    z-index: 41;
    margin: auto;
    height: fit-content;
    max-width: calc(100vw - 40px);
    max-height: calc(100vh - 60px);
    overflow: auto;
    padding: 22px 24px;
    outline: none;
    box-shadow: var(--shadow-pop);
    border-color: var(--border);
    animation: rise 0.2s var(--ease);
  }
  h2 {
    display: flex;
    gap: 10px;
    align-items: center;
    margin: 0 0 8px;
    font-size: var(--fs-xl);
    font-weight: 650;
  }
  @keyframes fade {
    from {
      opacity: 0;
    }
  }
  @keyframes rise {
    from {
      transform: translateY(10px) scale(0.98);
    }
  }
</style>
