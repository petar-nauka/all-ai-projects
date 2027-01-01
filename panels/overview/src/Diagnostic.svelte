<!-- The numbers of the diagnostic view: tasks in work, living processes, the queue. The window
  puts it only in that view. Nothing while it gives no numbers. -->
<script lang="ts">
  import { begin, picture } from "./picture.svelte";

  begin();
</script>

{#if picture.diagnostic}<span data-diagnostic>{picture.diagnostic}</span>{/if}
