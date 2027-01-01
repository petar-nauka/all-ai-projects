<!-- The two numbers of a project, or of several together, apart: how many sessions work and how
  many wait for the person. Nothing when both are none. For a tab, the list of projects and the
  heading of a group in it. -->
<script lang="ts">
  import { begin, colourOf, numbersOf, signOf } from "./picture.svelte";

  type Props = { project: number; projects?: undefined } | { projects: readonly number[]; project?: undefined };
  let { project, projects }: Props = $props();
  begin();
  const all = $derived(projects ?? [project!]);
  const one = $derived(numbersOf(all));
</script>

{#if one.works || one.waits}
  <span class="numbers" data-numbers={all.join(" ")} title={one.words} role="img" aria-label={one.words}>
    {#if one.works}<span data-works={one.works} class="works" style:--state={colourOf("works")}><i>{signOf("works")}</i>{one.works}</span>{/if}
    {#if one.waits}<span data-waits={one.waits} class="waits" style:--state={colourOf("waits")}><i>{signOf("waits")}</i>{one.waits}</span>{/if}
  </span>
{/if}

<style>
  /* A name that begins with --f-overview- is of the look: theme/looks/panels/overview/README.md. What
     stands after it is what the two older looks draw. */
  .numbers {
    display: inline-flex;
    align-items: var(--f-overview-lamp-align, normal);
    gap: var(--f-overview-lamp-gap, 6px);
    font-family: var(--f-overview-lamp-family, inherit);
    font-size: var(--f-overview-lamp-letters, inherit);
    font-variant-numeric: tabular-nums;
    line-height: var(--f-overview-lamp-line, inherit);
    white-space: nowrap;
  }

  i {
    margin-right: 2px;
    font-style: normal;
    font-size: 0.85em;
  }

  .works {
    padding: var(--f-overview-lamp-works-pad, 0);
    border: var(--f-overview-lamp-works-edge, 0 none);
    border-radius: var(--f-overview-lamp-corner, 0);
    background: var(--f-overview-lamp-works, none);
    color: var(--f-overview-lamp-works-ink, var(--state));
    font-weight: var(--f-overview-lamp-works-weight, inherit);
  }

  .waits {
    padding: var(--f-overview-lamp-waits-pad, 0 5px);
    border: var(--f-overview-lamp-waits-edge, 1px solid);
    border-radius: var(--f-overview-lamp-corner, 8px);
    background: var(--f-overview-lamp-waits, none);
    color: var(--f-overview-lamp-waits-ink, var(--state));
    font-weight: 600;
  }
</style>
