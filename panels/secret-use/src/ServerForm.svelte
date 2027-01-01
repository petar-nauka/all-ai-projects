<!-- A new MCP server, or a change of one. Its key is chosen by name; the value is nowhere here. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { serverShort, type OfProject, type ServerDraft, type Servers } from "./serverBridge";
  import { fitting, S, same } from "./serverWords";

  type Props = {
    page: Servers;
    draft: ServerDraft;
    isNew: boolean;
    busy: boolean;
    problem: string;
    next: (draft: ServerDraft) => void;
    close: () => void;
  };
  let { page, draft: given, isNew, busy, problem, next, close }: Props = $props();

  const own = $props.id();
  // It is made anew for each server.
  const draft = $state(untrack(() => structuredClone($state.snapshot(given))));
  /** Until he writes one himself, or for one that has it already. */
  let proposes = untrack(() => isNew && !given.short);

  let asked = 0;
  async function propose() {
    if (!proposes) return;
    const mine = ++asked;
    const short = draft.name.trim() ? await serverShort(draft.name).catch(() => "") : "";
    if (mine === asked && proposes) draft.short = short;
  }

  /** The projects of the window, and after them those of the server that are gone. */
  const offered = $derived([...page.projects, ...given.projects.filter((one) => !page.projects.some((p) => same(p, one))).map((one) => ({ ...one, name: S.goneProject }))]);
  const tick = ({ number, folder }: OfProject, on: boolean) => {
    const rest = draft.projects.filter((one) => !same(one, { number, folder }));
    draft.projects = on ? [...rest, { number, folder }] : rest;
  };

  const keys = $derived(fitting(page.keys, draft));
  /** One that does not fit any more is not chosen, and he sees it. */
  const chosen = $derived(keys.some((one) => one.number === draft.key?.secret) ? draft.key : null);
  function choose(number: number) {
    draft.key = number ? { secret: number, into: draft.key?.into || (draft.address ? "Authorization" : ""), bearer: draft.address && (draft.key?.bearer ?? true) } : null;
  }
  function kind(address: boolean) {
    draft.address = address;
    if (address) draft.inProject = false;
    // A variable is no header.
    if (draft.key) draft.key = { ...draft.key, into: address ? "Authorization" : "", bearer: address };
  }
  function submit(e: SubmitEvent) {
    e.preventDefault();
    next({ ...$state.snapshot(draft), projects: draft.all ? [] : $state.snapshot(draft.projects), key: $state.snapshot(chosen) });
  }
</script>

<form onsubmit={submit} autocomplete="off">
  <label class="field">
    {S.name}
    <input type="text" name="name" placeholder={S.nameHint} maxlength="60" spellcheck="false" bind:value={draft.name} oninput={() => void propose()} />
  </label>
  <div class="field">
    <label for="{own}-short">{S.short}</label>
    <input id="{own}-short" type="text" name="short" lang="en" maxlength="24" spellcheck="false" aria-describedby="{own}-short-hint" bind:value={draft.short} oninput={() => (proposes = false)} />
    <small id="{own}-short-hint">{S.shortHint}</small>
  </div>

  <fieldset>
    <legend>{S.kind}</legend>
    <label class="tick"><input type="radio" name="kind" value="program" checked={!draft.address} onchange={() => kind(false)} /> {S.isProgram}</label>
    <label class="tick"><input type="radio" name="kind" value="address" checked={draft.address} onchange={() => kind(true)} /> {S.isAddress}</label>
  </fieldset>
  <div class="field">
    <label for="{own}-line">{draft.address ? S.addressField : S.line}</label>
    <textarea id="{own}-line" name="line" lang="en" rows={draft.address ? 1 : 2} placeholder={draft.address ? S.addressHint : S.lineHint} spellcheck="false" aria-describedby="{own}-line-hint" bind:value={draft.line}></textarea>
    <small id="{own}-line-hint">{draft.address ? S.addressMore : S.lineMore}</small>
  </div>

  {#if !draft.address}
    <div class="field">
      <label class="tick plain"><input type="checkbox" name="in-project" aria-describedby="{own}-in-project-hint" bind:checked={draft.inProject} /> {S.inProject}</label>
      <small id="{own}-in-project-hint">{S.inProjectHint}</small>
    </div>
  {/if}

  <fieldset>
    <legend>{S.projects}</legend>
    <label class="tick"><input type="radio" name="whom" value={false} bind:group={draft.all} /> {S.chosen}</label>
    {#if !draft.all}
      <div class="inside">
        {#each offered as project (`${project.number} ${project.folder}`)}
          <label class="tick" title={project.folder}>
            <input type="checkbox" data-project={project.number} checked={draft.projects.some((one) => same(one, project))} onchange={(e) => tick(project, e.currentTarget.checked)} />
            {project.name}
          </label>
        {:else}
          <p class="soft">{S.noProjects}</p>
        {/each}
      </div>
    {/if}
    <label class="tick"><input type="radio" name="whom" value={true} bind:group={draft.all} /> {S.all}</label>
  </fieldset>

  <fieldset>
    <legend>{S.clients}</legend>
    <label class="tick"><input type="checkbox" name="claude" bind:checked={draft.claude} /> Claude Code</label>
    <label class="tick"><input type="checkbox" name="codex" bind:checked={draft.codex} aria-describedby="{own}-codex-hint" /> {S.codexInTalk}</label>
    <small id="{own}-codex-hint">{draft.address ? S.codexNoLogin : S.codexAsks}</small>
  </fieldset>

  <div class="field">
    <label for="{own}-key">{S.key}</label>
    <select id="{own}-key" name="key" value={chosen?.secret ?? 0} onchange={(e) => choose(Number(e.currentTarget.value))}>
      <option value={0}>{S.noKeyChosen}</option>
      {#each keys as one (one.number)}<option value={one.number}>{one.name}</option>{/each}
    </select>
    {#if !keys.length}<small data-no-keys>{S.noKeys}</small>{/if}
  </div>
  {#if chosen && draft.key}
    <div class="field">
      <label for="{own}-into">{draft.address ? S.header : S.variable}</label>
      <input id="{own}-into" type="text" name="into" lang="en" maxlength="100" spellcheck="false" aria-describedby="{own}-into-hint" bind:value={draft.key.into} />
      <small id="{own}-into-hint">{draft.address ? S.headerHint : S.variableHint}</small>
    </div>
    {#if draft.address}
      <label class="tick"><input type="checkbox" name="bearer" bind:checked={draft.key.bearer} /> {S.bearer}</label>
      <p class="soft" data-n8n>{S.onlyWatched}</p>
    {/if}
    <p class="soft">{S.keyWhere}</p>
  {/if}

  {#if problem}<p class="bad" role="alert" data-problem>{problem}</p>{/if}
  <div class="ways">
    <button type="submit" data-control="main" data-do="next" disabled={busy}>{S.next}</button>
    <button type="button" data-control="quiet" data-do="cancel" disabled={busy} onclick={close}>{S.cancel}</button>
    {#if busy}<span class="soft" role="status">{S.looking}</span>{/if}
  </div>
</form>

<style>
  form,
  .field,
  fieldset,
  .inside {
    display: grid;
    min-width: 0;
  }

  form {
    gap: 14px;
  }

  .field {
    gap: 4px;
    justify-items: start;
    font-weight: 600;
  }

  fieldset {
    gap: 6px;
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    padding: 0 0 4px;
    font-weight: 600;
  }

  .inside {
    gap: 6px;
    max-height: 180px;
    padding-inline-start: 22px;
    overflow: auto;
  }

  .tick {
    display: flex;
    align-items: baseline;
    gap: 7px;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .plain {
    font-weight: 400;
  }

  input[type="text"],
  textarea,
  select {
    width: min(100%, 420px);
    padding: 5px 8px;
    border: 1px solid var(--field-line, light-dark(#cecece, #3c3c3c));
    border-radius: var(--f-secret-use-word, 4px);
    background: var(--field, light-dark(#ffffff, #313131));
    color: var(--on-field, inherit);
    font: inherit;
    font-weight: 400;
  }

  textarea {
    width: 100%;
    font: 12.5px/1.5 Consolas, "Cascadia Mono", monospace;
    resize: vertical;
  }

  small,
  .soft {
    color: var(--soft, light-dark(#616161, #a6a6a6));
    font-weight: 400;
  }

  small {
    font-size: 0.93em;
  }

  p {
    margin: 0;
  }

  .bad {
    color: var(--bad, light-dark(#b01011, #f88070));
    overflow-wrap: anywhere;
  }

  .ways {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
  }
</style>
