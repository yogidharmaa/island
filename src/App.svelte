<script lang="ts">
  import { onMount } from 'svelte';
  import { store } from './lib/state.svelte';
  import Island from './shell/Island.svelte';

  onMount(() => {
    void store.boot();
    const noMenu = (e: MouseEvent) => e.preventDefault();
    document.addEventListener('contextmenu', noMenu);
    return () => document.removeEventListener('contextmenu', noMenu);
  });

  $effect(() => {
    document.documentElement.lang = store.lang;
  });

  // Browser shortcuts make no sense inside a widget (reload, print, find…).
  const BLOCKED = new Set(['F3', 'F5', 'F7', 'F12']);

  function onKey(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.preventDefault();
      store.back();
      return;
    }
    if (import.meta.env.PROD) {
      const k = e.key.toLowerCase();
      if (BLOCKED.has(e.key) || (e.ctrlKey && ['r', 'p', 'f', 'g', 'u', 'j', 's'].includes(k))) {
        e.preventDefault();
      }
    }
  }
</script>

<svelte:window onkeydown={onKey} onblur={() => store.onBlur()} />

<Island />
