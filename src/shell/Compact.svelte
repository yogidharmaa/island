<script lang="ts">
  // Resting island: live speed (V.3) or the activity that currently owns the
  // island (due reminder, upcoming reminder, calendar event).
  import { store } from '../lib/state.svelte';
  import { speedParts } from '../lib/format';
  import { contentIn, contentOut } from '../lib/transitions';
  import Icon from '../ui/Icon.svelte';
  import Bars from '../modules/speed/Bars.svelte';

  const p = $derived(store.primary);
  const down = $derived(speedParts(store.tick.down));
  const up = $derived(speedParts(store.tick.up));
  const pulseOn = $derived(store.settings.alertPulse);
  const urgent = $derived(
    !!p && (p.kind === 'due' || (p.source === 'calendar' && (p.startsAt ?? 0) <= store.now)),
  );
</script>

{#key p?.id ?? 'speed'}
  <div class="cmp" in:contentIn={{ delay: 40, duration: 220 }} out:contentOut>
    {#if !p}
      <span class="spd down num" class:hi={pulseOn && store.tick.downHigh}>↓ {down[0]} {down[1]}</span>
      <Bars />
      <span class="spd up num" class:hi={pulseOn && store.tick.upHigh}>↑ {up[0]} {up[1]}</span>
    {:else}
      <span class="ico {p.source}" class:urgent>
        <Icon name={p.source === 'calendar' ? 'calendar' : 'bell'} size={12} stroke={2.2} />
      </span>
      <span class="ttl ellipsis">{p.title}</span>
      <span class="lbl num {p.source}" class:urgent>{store.compactLabel(p)}</span>
    {/if}
  </div>
{/key}

<style>
  .cmp {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 9px;
    padding: 0 17px 0 16px;
  }
  .spd {
    font: 600 12.5px/1 var(--font);
    white-space: nowrap;
  }
  .spd.down {
    color: var(--teal);
  }
  .spd.up {
    color: var(--purp);
  }
  .spd.hi {
    animation: pulse-yel 1.2s ease-in-out infinite;
  }
  .ico {
    display: grid;
    place-items: center;
    flex: none;
    width: 22px;
    height: 22px;
    margin-left: -6px;
    border-radius: 50%;
    background: #1b1b20;
    color: var(--txt2);
  }
  .ico.reminder {
    background: var(--yel-fill);
    color: var(--yel);
  }
  .ico.calendar {
    background: #0c2533;
    color: var(--blue-rim);
  }
  .ico.urgent {
    animation: ring 1.4s ease-out infinite;
  }
  .ico.reminder.urgent {
    background: var(--yel);
    color: #1c1400;
  }
  .ico.calendar.urgent {
    background: var(--green-hi);
    color: #fff;
    animation: none;
  }
  .ttl {
    flex: 1;
    font: 600 12.5px/1 var(--font);
    color: var(--txt);
  }
  .lbl {
    flex: none;
    font: 600 12.5px/1 var(--font);
    color: var(--txt2);
  }
  .lbl.reminder.urgent {
    color: var(--yel);
  }
  .lbl.calendar {
    color: var(--blue-rim);
  }
  .lbl.calendar.urgent {
    color: #4ade80;
  }
</style>
