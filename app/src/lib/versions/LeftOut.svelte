<!-- What a version has left out, by reason: „Върни файлите“ changes none of them. -->
<script lang="ts">
  import { byReason, type Left, named } from "./versions";
  import { V } from "./words";

  let { left }: { left: Left[] } = $props();
  const reasons = $derived(byReason(left));
</script>

<ul data-what="left-out">
  {#each reasons as { why, paths } (why)}
    <li data-why={why}>{V.why[why]}: {named(paths)}</li>
  {/each}
</ul>

<style>
  ul {
    margin: 4px 0 0;
    padding: 0;
    list-style: none;
  }
  li {
    padding-block: 2px;
    overflow-wrap: anywhere;
  }
</style>
