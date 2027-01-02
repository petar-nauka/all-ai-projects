<!-- The question before a project goes out of the program. What goes with it only the window
  knows: until it has said so, there is nothing to agree with. -->
<script lang="ts">
  import { untrack } from "svelte";
  import type { Project } from "./list";
  import Question from "./Question.svelte";
  import { W, whyWords } from "./words";

  type Props = { project: Pick<Project, "name" | "folder">; goesWith: () => string | Promise<string>; act: () => void | Promise<void>; close: () => void };
  let { project, goesWith, act, close }: Props = $props();
  const words = untrack(async () => (await goesWith()).trim());
  let ready = $state(false);
  words.then((said) => (ready = !!said), () => {});
</script>

<Question title={W.removeTitle(project.name)} action={W.removeNow} danger {ready} {act} {close}>
  {#await words}
    <p>{W.asking}</p>
  {:then said}
    <p data-is="goes">{said}</p>
  {:catch why}
    <p role="alert">{whyWords(why)}</p>
  {/await}
  <p class="soft">{project.folder}</p>
</Question>

<style>
  p {
    margin: 0 0 8px;
    white-space: pre-line;
    overflow-wrap: anywhere;
  }

  .soft {
    color: var(--soft, light-dark(#616161, #a6a6a6));
  }

  [role="alert"] {
    color: var(--bad, light-dark(#b01011, #f88070));
  }
</style>
