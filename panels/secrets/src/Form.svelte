<!-- A new secret, or a change of one. The value that is kept is never put here: an empty field
  leaves it as it is. -->
<script lang="ts">
  import { type Draft, keep, type Page, type Secret, type Tick } from "./bridge";
  import Dialog from "./Dialog.svelte";
  import Hold from "./Hold.svelte";
  import { asTrouble, looksLikeKey, paysWords, projectWords, same, troubleWords, W } from "./words";

  /** `done` hears whether the value that was kept still stands in the clipboard. */
  /** `unlock`: it was locked while he typed. Gives whether it is open again. */
  type Props = { page: Page; secret?: Secret; done: (stays: boolean) => void; unlock: () => Promise<boolean>; close: () => void };
  let { page, secret, done, unlock, close }: Props = $props();

  // What the form begins with. It is made anew for each secret.
  // svelte-ignore state_referenced_locally
  let name = $state(secret?.name ?? "");
  // svelte-ignore state_referenced_locally
  let address = $state(secret?.address ?? "");
  // svelte-ignore state_referenced_locally
  let note = $state(secret?.note ?? "");
  let value = $state("");
  // svelte-ignore state_referenced_locally
  let ticks = $state.raw<Tick[]>(secret?.projects ?? []);
  // A new one is for all: who has put it here wants it used (the owner, 2027-01-01).
  // svelte-ignore state_referenced_locally
  let all = $state(secret?.all ?? true);
  // svelte-ignore state_referenced_locally
  let ask = $state(secret?.ask ?? false);
  let clear = $state(false);
  /** The last paste in the form was the value. The clipboard is not read, and not cleared: the program
   * clears only what it copied itself. */
  let pasted = false;
  /** What he was asked about, and when: the second press holds for the same text alone, and not for a double click. */
  let asked = { text: "", at: 0 };

  /** The projects of the window, and after them those that the secret is for and that are gone. */
  // svelte-ignore state_referenced_locally
  const offered: Tick[] = [...page.projects, ...ticks.filter((tick) => !page.projects.some((p) => same(p, tick)))];

  const tick = (project: Tick, on: boolean) => (ticks = on ? [...ticks, { number: project.number, folder: project.folder }] : ticks.filter((t) => !same(t, project)));
  /** A key in one of the fields that sessions see. What stands there from before was seen already. */
  const sure = () => {
    const seen = [[name, secret?.name], [address, secret?.address], [note, secret?.note]] as const;
    const text = seen.filter(([now, was]) => now !== was && looksLikeKey(now)).map(([now]) => now).join("\n");
    // The value itself is refused where it is kept, and without a question.
    if (value.split("\n").some((line) => line.trim().length >= 8 && text.includes(line.trim()))) return;
    if (!text || (text === asked.text && Date.now() - asked.at > 800)) return;
    if (text !== asked.text) asked = { text, at: Date.now() };
    throw { kind: "looksLikeKey", more: "" };
  };
  const act = async () => {
    sure();
    const stays = pasted && !!value;
    const draft: Draft = { name, address, note, value: secret && !value ? null : value, all, projects: all ? [] : ticks, ask };
    const put = () => keep(secret?.number ?? null, draft);
    await put().catch(async (why) => {
      if (asTrouble(why).kind !== "locked" || !(await unlock())) throw why;
      await put();
    });
    value = "";
    done(stays);
  };
  /** Out of this field a value would go without the marks for Windows, and nobody would clear it. */
  const no = (e: Event) => e.preventDefault();
</script>

<Dialog name="form" title={secret ? W.changeTitle : W.newTitle} action={W.save} say={(why) => troubleWords(why, () => secret?.name)} {act} {close}>
  <label class="line">
    {W.name}
    <input type="text" data-field="name" placeholder={W.nameHint} maxlength={page.longestName} spellcheck="false" autocomplete="off" bind:value={name} onpaste={() => (pasted = false)} />
  </label>
  <div class="line">
    <label for="secret-value">{secret ? W.newValue : W.value}</label>
    <!-- No field for a password: that one drops the line ends of a key. -->
    <textarea
      id="secret-value"
      data-field="value"
      class={{ clear }}
      rows="3"
      placeholder={secret ? W.sameHint : W.valueHint}
      spellcheck="false"
      autocomplete="off"
      autocapitalize="off"
      bind:value
      onpaste={() => (pasted = true)}
      oncopy={no}
      oncut={no}
      ondragstart={no}
      oncontextmenu={no}
    ></textarea>
    {#if value}
      {#if secret && paysWords(secret, true)}<p class="note" role="status" data-what="pays">{paysWords(secret, true)}</p>{/if}
      <div class="under"><Hold start={() => (clear = true)} stop={() => (clear = false)} /></div>
      {#if value !== value.trim()}
        <p class="note" role="status" data-edges>
          {W.edges}
          <button type="button" data-control="quiet" data-do="trim" onclick={() => (value = value.trim())}>{W.trim}</button>
        </p>
      {/if}
    {/if}
  </div>
  <div class="line">
    <label for="secret-address">{W.address}</label>
    <input id="secret-address" type="text" inputmode="url" data-field="address" placeholder={W.addressHint} maxlength={page.longestNote} spellcheck="false" autocomplete="off" aria-describedby="secret-note-who" bind:value={address} onpaste={() => (pasted = false)} />
  </div>
  <div class="line">
    <label for="secret-note">{W.note}</label>
    <input id="secret-note" type="text" data-field="note" placeholder={W.noteHint} maxlength={page.longestNote} spellcheck="false" autocomplete="off" aria-describedby="secret-note-who" bind:value={note} onpaste={() => (pasted = false)} />
    <p class="note" id="secret-note-who">{W.noteWho}</p>
  </div>
  <fieldset>
    <legend>{W.projects}</legend>
    <label class="tick"><input type="radio" name="whom" data-whom="chosen" bind:group={all} value={false} /> {W.chosen}</label>
    {#if !all}
      <div class="projects">
        {#each offered as project (`${project.number} ${project.folder}`)}
          <label class="tick" title={project.folder}>
            <input type="checkbox" data-project={project.number} checked={ticks.some((t) => same(t, project))} onchange={(e) => tick(project, e.currentTarget.checked)} />
            {projectWords(project, page.projects)}
          </label>
        {:else}
          <p class="note">{W.noProjects}</p>
        {/each}
      </div>
    {/if}
    <label class="tick"><input type="radio" name="whom" data-whom="all" bind:group={all} value={true} /> {W.all}</label>
    {#if all}<p class="note under-all">{W.allHint}</p>{/if}
  </fieldset>
  <label class="tick"><input type="checkbox" data-field="ask" bind:checked={ask} /> {W.ask}</label>
  <p class="note">{W.askHint}</p>
</Dialog>

<style>
  .line {
    display: flex;
    flex-direction: column;
    gap: 3px;
    margin-bottom: 10px;
  }

  input[type="text"],
  textarea {
    width: 100%;
    padding: 4px 8px;
    border: 1px solid var(--field-line, light-dark(#cecece, #3c3c3c));
    border-radius: var(--f-secrets-field, 6px);
    corner-shape: var(--f-secrets-curve, round);
    background: var(--field, light-dark(#ffffff, #313131));
    color: var(--on-field, inherit);
    font: inherit;
  }

  textarea {
    resize: vertical;
    font-family: Consolas, "Cascadia Mono", monospace;
    font-size: 13px;
    -webkit-text-security: disc;
  }

  textarea.clear {
    -webkit-text-security: none;
  }

  input::placeholder,
  textarea::placeholder {
    color: var(--field-hint, light-dark(#616161, #9d9d9d));
    font-family: inherit;
  }

  textarea::placeholder {
    font-family: "Segoe UI", system-ui, sans-serif;
    -webkit-text-security: none;
  }

  :is(input, textarea):focus-visible {
    outline: 2px solid var(--focus, light-dark(#005fb8, #0078d4));
    outline-offset: 1px;
  }

  fieldset {
    margin: 0 0 10px;
    padding: 4px 10px 8px;
    border: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    border-radius: var(--f-secrets-field, 6px);
    corner-shape: var(--f-secrets-curve, round);
  }

  /* Only the projects scroll: both ways stay in sight. */
  .projects {
    max-height: 150px;
    margin-left: 22px;
    overflow: auto;
  }

  .under-all {
    margin-left: 22px;
  }

  .tick {
    display: flex;
    align-items: baseline;
    gap: 8px;
    padding: 3px 0;
    overflow-wrap: anywhere;
  }

  .note {
    margin: 0;
    color: var(--soft, light-dark(#616161, #9d9d9d));
    font-size: 0.93em;
  }
</style>
