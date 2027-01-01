<!-- The sign of a button that is a sign alone, as the window draws it. Without one from the window
  the button keeps its words. This panel draws none itself and loads none by path: the window
  reaches it through a link, and there such a path leads to nothing. -->
<script lang="ts" module>
  import type { Snippet } from "svelte";

  /** Names of `project-desk/theme/signs`. */
  export type SignName = "menu" | "close" | "copy";
  /** The size is in pixels, and is not given where it is 16. */
  export type Signs = Snippet<[name: SignName, size?: number]>;
</script>

<script lang="ts">
  let { name, sign, words }: { name: SignName; sign?: Signs; words: string } = $props();
</script>

{#if sign}{@render sign(name)}{:else}{words}{/if}
