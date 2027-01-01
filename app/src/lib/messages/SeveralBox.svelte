<!-- One text to several sessions: first to whom, then how far each has come. Nothing goes before the press. -->
<script lang="ts">
  import { accountName } from "../desk";
  import { markWords } from "../marks";
  import { room } from "../room.svelte";
  import { isOver } from "./follow";
  import { messages } from "./messages.svelte";
  import { type Asked, several } from "./several.svelte";
  import { M } from "./words";

  const S = M.several;
  let problem = $state("");
  const going = $derived(several.sent.length > 0);
  const rows = $derived(going ? several.sent : several.all);
  /** By their projects, in the order of the window. */
  const projects = $derived([...new Map(rows.map((r) => [r.project.id, r.project])).values()]);
  const allOver = $derived(going && several.sent.every(({ session }) => isOver(several.steps.get(session.id)?.step ?? "given")));

  function close() {
    several.open = false;
    void room.toFrontHalf();
  }
  function send() {
    problem = several.fault();
    if (!problem) several.send();
  }
  function go({ project, session }: Asked) {
    several.open = false;
    void room.go({ project: project.id, session: session.id, task: null });
  }
  const take = (e: Event) => (several.text = messages.ready[Number((e.currentTarget as HTMLSelectElement).value)]?.text ?? several.text);
  /** What a press would do in this session now. */
  function does({ session }: Asked): string {
    const way = several.way(session);
    if (way.how === "no" && way.why === "occupied") return M.why.occupied;
    return way.how === "send" ? "" : way.how === "put" ? (several.asks(session) ? "" : S.yours) : way.how === "no" ? "" : M.how[way.how];
  }
  const openDialog = (dialog: HTMLDialogElement) => dialog.showModal();
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog {@attach openDialog} data-what="several" aria-labelledby="several-head" onclose={close}>
  <div class="box">
    <h2 id="several-head">{S.head}</h2>
    {#if going}
      <p role="status" data-what="count">{S.done(several.count("done"), several.sent.length, several.count("asks"))}{allOver ? ` ${S.allOver}` : ""}</p>
    {:else}
      <div class="text">
        <select aria-label={M.ready} data-field="ready" onchange={take}>
          <option value="-1">{S.own}</option>
          {#each messages.ready as one, i (one)}<option value={i} selected={one.text === several.text}>{one.name}</option>{/each}
        </select>
        <textarea rows="4" aria-label={M.text} data-field="text" bind:value={several.text}></textarea>
      </div>
    {/if}

    <div class="list">
      {#each projects as project (project.id)}
        <section>
          <h3>{project.name}</h3>
          <ul>
            {#each rows.filter((r) => r.project.id === project.id) as row (row.session.id)}
              {const session = $derived(row.session)}
              {const now = $derived(several.steps.get(session.id))}
              <li data-session={session.id} data-step={going ? now?.step : undefined}>
                <label>
                  {#if !going}
                    <input
                      type="checkbox"
                      checked={several.ticked(session)}
                      disabled={several.way(session).how === "no" || several.asks(session)}
                      onchange={(e) => several.tick(session, e.currentTarget.checked)}
                    />
                  {/if}
                  <span>
                    {session.name} · {session.program} · {accountName(room.profileLabel(session.profile))}
                    {#if room.pays(session)}<strong>{S.pays}</strong>{/if}
                  </span>
                </label>
                <span class="state">
                  {#if going && now}
                    {now.step === "not" ? S.not(now.why ?? "") : S.steps[now.step]}
                  {:else}
                    {markWords(session.id)}{does(row) ? ` · ${does(row)}` : ""}
                  {/if}
                </span>
                {#if going || several.asks(session)}
                  <button type="button" data-control="quiet" data-do="open-session" aria-label={`${S.open}: ${session.name}`} onclick={() => go(row)}>{S.open}</button>
                {/if}
              </li>
            {/each}
          </ul>
        </section>
      {:else}
        <p>{S.none}</p>
      {/each}
    </div>

    <p class="soft">{going ? S.doneMeans : S.costs}</p>
    {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
    <footer>
      {#if going}
        <button type="button" data-control="quiet" data-do="anew" onclick={() => several.anew()}>{S.anew}</button>
        <button type="button" data-control="main" data-do="close" onclick={close}>{M.close}</button>
      {:else}
        <button type="button" data-control="quiet" data-do="cancel" onclick={close}>{M.cancel}</button>
        <button type="button" data-control="main" data-do="send" disabled={!several.chosen.length} onclick={send}>{S.send(several.chosen.length)}</button>
      {/if}
    </footer>
  </div>
</dialog>

<style>
  dialog {
    width: min(760px, calc(100vw - 40px));
    max-height: 84vh;
    margin: auto;
    padding: 0;
    border: 1px solid var(--float-line);
    border-radius: var(--f-box-corner);
    corner-shape: var(--f-curve);
    background: var(--float);
    color: var(--text);
    box-shadow: var(--f-box-shadow);
  }
  dialog::backdrop {
    background: var(--veil);
  }
  .box {
    display: grid;
    gap: 10px;
    padding: 14px 16px;
  }
  .text {
    display: grid;
    gap: 6px;
    justify-items: start;
  }
  h2,
  h3,
  p {
    margin: 0;
  }
  h2 {
    font-size: 17px;
    font-weight: 600;
  }
  h3 {
    font-size: 13px;
    font-weight: 600;
    color: var(--soft);
  }
  select,
  textarea {
    padding: 5px 8px;
    border: 1px solid var(--field-line);
    border-radius: var(--f-small-corner);
    background: var(--field);
    color: var(--on-field, inherit);
    font: inherit;
  }
  textarea {
    width: 100%;
    box-sizing: border-box;
    resize: vertical;
  }
  .list {
    display: grid;
    gap: 8px;
    max-height: 42vh;
    overflow: auto;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: var(--control-space);
    padding: 3px 0;
  }
  label {
    display: flex;
    flex: 1;
    gap: 8px;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .state {
    max-width: 50%;
    text-align: right;
  }
  .soft,
  .state {
    color: var(--soft);
    font-size: 13px;
  }
  .problem {
    color: var(--bad);
  }
  footer {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--control-space);
  }
</style>
