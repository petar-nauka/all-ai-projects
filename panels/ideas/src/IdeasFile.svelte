<!-- Which file of the project holds its ideas. A new one replaces none, and one that is there is only
  pointed at by the user, in the dialog of Windows. -->
<script lang="ts">
  import { type IdeasDesk, type Project } from "./ideas.svelte.ts";
  import { faultWords, W } from "./words.ts";

  type Props = { ideas: IdeasDesk; project: Project; close: () => void };
  let { ideas, project, close }: Props = $props();

  let fresh = $state(true);
  let name = $state(W.first);
  let chosen = $state("");
  let problem = $state("");
  let works = $state(false);
  const file = $derived(fresh ? name.trim() : chosen);

  async function act(what: () => Promise<unknown>) {
    if (works) return;
    [works, problem] = [true, ""];
    await what().catch((fault: unknown) => (problem = faultWords(fault)));
    works = false;
  }

  const choose = () =>
    act(async () => {
      fresh = false;
      chosen = (await ideas.choose(project.id, W.chooseTitle)) ?? chosen;
    });
  function keep(e: SubmitEvent) {
    e.preventDefault();
    if (!file) return;
    void act(async () => {
      await ideas.keepIn(project.id, fresh && !/\.md$/i.test(file) ? `${file}.md` : file, fresh);
      close();
    });
  }
</script>

<dialog {@attach (dialog) => dialog.showModal()} aria-label={W.fileTitle(project.name)} data-ideas="file" oncancel={(e) => (e.preventDefault(), close())}>
  <form onsubmit={keep}>
    <h2>{W.fileTitle(project.name)}</h2>
    <div class="choice">
      <label><input type="radio" name="which" value={true} bind:group={fresh} /> {W.fresh}</label>
      <input type="text" data-field="name" aria-label={W.name} maxlength="120" spellcheck="false" bind:value={name} onfocus={() => (fresh = true)} />
    </div>
    <div class="choice">
      <label><input type="radio" name="which" value={false} bind:group={fresh} /> {W.existing}</label>
      <span class="soft">{chosen}</span>
      <button type="button" data-control="quiet" data-do="choose" onclick={choose}>{W.choose}</button>
    </div>
    <p>{W.adds}</p>
    <p>{W.partOf}</p>
    {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
    <div class="actions">
      <button type="button" data-control="quiet" onclick={close}>{W.cancel}</button>
      <button type="submit" data-control="main" data-do="keep-there" disabled={!file || works}>{W.keepThere}</button>
    </div>
  </form>
</dialog>

<style>
  dialog {
    width: min(520px, calc(100vw - 32px));
    max-height: calc(100vh - 32px);
    padding: 16px 20px;
    border: 1px solid var(--float-line);
    border-radius: var(--f-ideas-box, 10px);
    corner-shape: var(--f-ideas-curve, round);
    background: var(--float);
    color: var(--text);
    box-shadow: var(--f-ideas-shadow, 0 8px 28px var(--shadow));
  }
  dialog::backdrop {
    background: var(--veil);
  }
  form {
    display: grid;
    gap: 10px;
  }
  h2,
  p {
    margin: 0;
  }
  h2 {
    font-size: 17px;
    font-weight: 600;
  }
  .choice {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
  }
  label {
    flex: 0 0 130px;
  }
  [type="text"] {
    flex: 1 1 200px;
    min-height: 28px;
    padding: 3px 8px;
    border: 1px solid var(--field-line);
    border-radius: var(--f-ideas-field, 6px);
    background: var(--field);
    color: var(--on-field);
    font: inherit;
  }
  [type="text"]:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 1px;
  }
  .soft {
    color: var(--soft);
    overflow-wrap: anywhere;
  }
  .bad {
    color: var(--bad);
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--control-space);
  }
</style>
