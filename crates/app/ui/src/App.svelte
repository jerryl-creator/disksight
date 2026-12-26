<script lang="ts">
  // The window, in three panes: drives on the left, the page in the middle
  // (with the job tray under it), details of the selection on the right.
  import { onMount } from 'svelte';
  import { app } from './lib/state.svelte';
  import DriveRail from './components/DriveRail.svelte';
  import PageHeader from './components/PageHeader.svelte';
  import Inspector from './components/Inspector.svelte';
  import JobTray from './components/JobTray.svelte';
  import Menu from './components/Menu.svelte';
  import CloseDialog from './components/CloseDialog.svelte';
  import Toasts from './components/Toasts.svelte';
  import Palette from './components/Palette.svelte';
  import { pageOpened } from './lib/notify';
  import DriveOverview from './pages/DriveOverview.svelte';
  import AllDrives from './pages/AllDrives.svelte';
  import Space from './pages/Space.svelte';
  import Health from './pages/Health.svelte';
  import Tests from './pages/Tests.svelte';
  import Partitions from './pages/Partitions.svelte';
  import Recovery from './pages/Recovery.svelte';

  onMount(() => {
    app.start();
  });

  $effect(() => pageOpened(app.pageKey()));

  /** Ctrl+K opens the search, unless a dialog or menu waits for an answer. */
  function keys(e: KeyboardEvent) {
    if (e.key === 'Escape' && app.narrow && app.inspecting && !e.defaultPrevented && !document.querySelector('[data-dialog-content], [role=menu], [data-popover-content]')) app.closeOver();
    if (!(e.ctrlKey || e.metaKey) || e.altKey || e.shiftKey || (e.key.toLowerCase() !== 'k' && e.code !== 'KeyK')) return;
    e.preventDefault();
    if (app.paletteOpen) app.paletteOpen = false;
    else if (!document.querySelector('[data-dialog-content], [role=menu]')) {
      app.settingsOpen = false;
      app.paletteOpen = true;
    }
  }

  // Pages that fill the pane (maps, lists) rather than read as a column.
  const files = $derived(app.place === 'drive' && app.tab === 'recover' && app.subOf('recover') === 'files');
  const wide = $derived(app.place === 'folders' || (app.place === 'drive' && app.tab === 'space') || files);

  let width = $state(window.innerWidth);
  $effect(() => {
    app.narrow = width < 1100;
  });
</script>

<svelte:window onkeydown={keys} bind:innerWidth={width} />

{#key app.langGen}
  <div class="shell">
    <DriveRail />
    <div class="center">
    {#if app.place === 'drive' && app.drive}
      <PageHeader drive={app.drive} tab={app.tab} />
    {/if}
    <main class="scroll">
      <div class="content" class:wide>
        {#if app.place === 'drive' && app.drive}
          {#key `${app.drive.name}/${app.tab}/${app.navGen}`}
            <div class="page">
              {#if app.tab === 'overview'}
                <DriveOverview drive={app.drive} index={app.sel} />
              {:else if app.tab === 'space'}
                <Space drive={app.drive} />
              {:else if app.tab === 'health'}
                <Health drive={app.drive} />
              {:else if app.tab === 'tests'}
                <Tests drive={app.drive} />
              {:else if app.tab === 'partitions'}
                <Partitions drive={app.drive} />
              {:else if app.tab === 'recover'}
                <Recovery drive={app.drive} />
              {/if}
            </div>
          {/key}
        {:else if app.place === 'folders'}
          <div class="page"><Space /></div>
        {:else}
          <div class="page"><AllDrives /></div>
        {/if}
      </div>
    </main>
    <JobTray />
    </div>
    {#if app.inspecting}<Inspector />{/if}
  </div>
  <Menu />
  <Palette />
  <Toasts />
  {#if app.closing}<CloseDialog />{/if}
{/key}

<style>
  .shell {
    position: relative;
    display: flex;
    height: 100%;
  }
  .center {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  main {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .content {
    container-type: inline-size;
    flex: 1;
    display: flex;
    flex-direction: column;
    width: 100%;
    max-width: 1180px;
    padding: 18px 22px 28px;
  }
  .content.wide {
    max-width: none;
  }
  .page {
    flex: 1;
    display: flex;
    flex-direction: column;
    animation: fade 0.2s var(--ease);
  }
  @keyframes fade {
    from {
      opacity: 0;
      transform: translateY(3px);
    }
  }
</style>
