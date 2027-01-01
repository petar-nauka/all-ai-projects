<!-- The one question before two makers read the same words. The answer is kept for the project. -->
<script lang="ts">
  import { allow } from "./bridge";
  import Dialog from "./Dialog.svelte";
  import { O } from "./opinionWords";
  import { list, makersWords, W } from "./words";

  /** `compares`: one of them is to read the answers of the others, and there is no table. */
  type Props = { project: number; makers: string[]; compares?: boolean; close: () => void; then?: () => void };
  let { project, makers, compares = false, close, then }: Props = $props();
</script>

<Dialog name="makers" title={W.makersTitle} action={W.makersYes} leave={W.makersNo} act={() => allow(project, true).then(then)} {close}>
  <p>{compares ? O.makers(list(makers)) : makersWords(makers)}</p>
  <p class="soft">{compares ? O.makersKept : W.makersKept}</p>
</Dialog>
