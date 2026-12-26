<script lang="ts" module>
  // One right-click menu for the whole window. Bits UI does the arrow keys,
  // typing a name to jump to it, and staying inside the window.
  export interface Item {
    icon: string;
    label: string;
    run: () => void;
    danger?: boolean;
  }
  let open = $state<{ x: number; y: number; items: Item[] } | null>(null);
  export function showMenu(e: MouseEvent, items: Item[]) {
    e.preventDefault();
    open = { x: e.clientX, y: e.clientY, items };
  }
</script>

<script lang="ts">
  import { DropdownMenu } from 'bits-ui';
  import Icon from './Icon.svelte';
</script>

<svelte:window onblur={() => (open = null)} />

{#if open}
  {@const m = open}
  <!-- A new spot gets a new menu, so the old one closing can't close it. -->
  {#key m}
    <DropdownMenu.Root bind:open={() => true, (v) => !v && open === m && (open = null)}>
      <DropdownMenu.Portal>
        <!-- preventScroll would also block a right-click somewhere else. -->
        <DropdownMenu.Content
          customAnchor={{ getBoundingClientRect: () => new DOMRect(m.x, m.y, 0, 0) }}
          side="bottom"
          align="start"
          collisionPadding={8}
          preventScroll={false}
          onkeydown={(e) => e.key === 'Tab' && (e.preventDefault(), (open = null))}
        >
          {#snippet child({ props, wrapperProps })}
            <div {...wrapperProps}>
              <div {...props} class="menu">
                {#each m.items as it}
                  <DropdownMenu.Item textValue={it.label} onSelect={() => it.run()}>
                    {#snippet child({ props })}
                      <div {...props} class="item" class:danger={it.danger}><Icon name={it.icon} size={15} /> {it.label}</div>
                    {/snippet}
                  </DropdownMenu.Item>
                {/each}
              </div>
            </div>
          {/snippet}
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
  {/key}
{/if}

<style>
  .menu {
    z-index: 50;
    min-width: 210px;
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    padding: 4px;
    box-shadow: var(--shadow-pop);
    outline: none;
    animation: pop 0.12s var(--ease);
  }
  @keyframes pop {
    from {
      opacity: 0;
      transform: scale(0.97);
    }
  }
  .item {
    display: flex;
    align-items: center;
    gap: 9px;
    min-height: var(--row);
    padding: 4px 10px;
    border-radius: var(--radius);
    outline: none;
    cursor: pointer;
  }
  .item:global([data-highlighted]) {
    background: var(--track);
  }
  .danger {
    color: var(--red);
  }
</style>
