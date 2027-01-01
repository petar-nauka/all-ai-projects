<script lang="ts">
  import { FileTree, type Session, type TreeFile } from "../../../panels/files/src";
  import { countDrafts, type Session as Work } from "./desk";
  import LimitsField from "./LimitsField.svelte";
  import { room } from "./room.svelte";
  import { W } from "./words";

  /** `sessions` can get a file now, and `give` gives it to one of them. `inFront` is the session that
   * the user looks at; nothing when that is a plain terminal, which has no account. */
  let { project, sessions, inFront, give }: { project: number; sessions: Session[]; inFront: Work | undefined; give: (to: Session, file: TreeFile, waits: () => boolean) => Promise<void> } = $props();

  const opened = $derived(room.files.get(project));
  const problem = $derived(room.filesProblem.get(project));

  /** The texts that wait for the folder: they are only seen when it opens. */
  let drafts = $state<number | null>(0);
  $effect(() => {
    drafts = 0;
    if (problem) void countDrafts(project).then((n) => (drafts = n), () => (drafts = null));
  });

  /** Kept by WebView2 in the data folder. */
  const READ = "files-note-read";
  let noted = $state(localStorage.getItem(READ) === "yes");

  function read() {
    localStorage.setItem(READ, "yes");
    noted = true;
  }
</script>

{#if !noted}
  <div class="note" data-what="files">
    {W.files.real}
    <button data-control="quiet" data-do="files-noted" onclick={read}>{W.files.noted}</button>
  </div>
{/if}
{#if opened}
  <div class="tree"><FileTree files={opened.files} {sessions} {give} /></div>
{:else if problem}
  <p class="bad" role="alert">{problem}</p>
  {#if drafts !== 0}
    <p class="kept" role="status" data-what="drafts">
      {drafts === null ? W.files.draftsNotKnown : W.files.drafts(drafts)}
    </p>
  {/if}
  <button data-control="quiet" data-do="files-again" onclick={() => room.openFiles(project)}>{W.files.again}</button>
{/if}
{#if inFront}
  <div class="room"></div>
  <LimitsField session={inFront} />
{/if}

<style>
  .tree {
    flex: 1;
    min-height: 0;
  }
  /* With the field under it a few files are still seen in a low window. While the note stands there is
     no room for all three: then the files give way, so that the field stays in sight. */
  .tree:not(.note ~ .tree):has(~ :global(.limits)) {
    min-height: 120px;
  }
  /** At the bottom, also when the folder is not open. */
  .bad ~ .room {
    flex: 1;
  }
  .note {
    margin: 10px 12px;
    padding: 8px 12px;
    border-radius: var(--f-note-corner);
    background: var(--page);
    font-size: 14px;
  }
  .bad {
    margin: 0;
    padding: 14px 14px 8px;
    color: var(--bad);
  }
  .kept {
    margin: 0;
    padding: 0 14px 10px;
    font-size: 14px;
  }
  .bad ~ button {
    align-self: start;
    margin-inline: 14px;
  }
</style>
