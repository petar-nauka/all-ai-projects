<!-- One text to one session at an hour. What it needs to go is said before it is set. -->
<script lang="ts">
  import { onMount } from "svelte";
  import type { Project, Session } from "../desk";
  import { limitsOf, type One } from "../limits";
  import { room } from "../room.svelte";
  import { hours } from "./hours.svelte";
  import { inWords } from "./messages.svelte";
  import { LONGEST_TEXT } from "./rules";
  import { afterLimit, ahead, clock, nextAt } from "./when";
  import { dayWords, M } from "./words";
  import { number } from "../../../../words/both.ts";

  let { project, session, text }: { project: Project; session: Session; text: string } = $props();

  const H = M.hour;
  // svelte-ignore state_referenced_locally
  const before = hours.all.get(session.id);
  // svelte-ignore state_referenced_locally
  let typed = $state(before?.text ?? text);
  let hour = $state(before && !before.why ? clock(before.at) : "");
  let problem = $state("");
  let now = $state.raw(new Date());
  /** The limit that he chose, or null for an hour of his own. */
  let chosen = $state.raw<One | null>(null);
  let told = $state.raw<One[]>([]);
  /** What is paid for each use waits for no limit: those that are told are of another login. */
  const pays = $derived(room.pays(session));
  const limits = $derived(ahead(told, now.getTime()));
  const at = $derived(nextAt(hour, now));

  onMount(() => {
    void limitsOf(session.id).then((all) => (told = all?.all ?? []));
    const each = setInterval(() => (now = new Date()), 5000);
    return () => clearInterval(each);
  });

  function close() {
    // Once it is closed nothing says any more for whom it was.
    const of = project.id;
    hours.box = null;
    if (room.current?.id === of) void room.toFrontHalf();
  }

  async function save(e: SubmitEvent) {
    e.preventDefault();
    // As the clock is at the press.
    const limit = (!pays && chosen) || undefined;
    const then = limit ? new Date(afterLimit(limit)) : nextAt(hour, new Date());
    problem = !typed.trim() ? M.needsText : typed.length > LONGEST_TEXT ? M.tooLong(number(LONGEST_TEXT)) : then ? "" : H.needsHour;
    if (problem || !then) return;
    try {
      await hours.set(session, typed, then.getTime(), limit && { minutes: limit.minutes });
      close();
    } catch (e) {
      problem = M.notKept(inWords(e));
    }
  }
  function nameOf(minutes: number | null): string {
    if (!minutes || minutes % 60) return M.limit.other;
    return minutes % 1440 ? M.limit.hours(minutes / 60) : M.limit.days(minutes / 1440);
  }
  function wordsOf(one: One): string {
    const at = new Date(one.resetsAt! * 1000);
    return M.limit.one(nameOf(one.minutes), dayWords(at, now), clock(at.getTime()), Math.max(0, Math.floor((now.getTime() - one.at) / 60_000)));
  }
  const openDialog = (dialog: HTMLDialogElement) => dialog.showModal();
</script>

<dialog {@attach openDialog} data-what="hour" aria-labelledby="hour-head" onclose={close}>
  <form onsubmit={save}>
    <h2 id="hour-head">{H.head(session.name, project.name)} {#if pays}<strong>{M.several.pays}</strong>{/if}</h2>
    <textarea rows="4" aria-label={M.text} data-field="text" bind:value={typed}></textarea>
    <label><input type="radio" name="when" value={null} bind:group={chosen} />
      {H.at} <input type="time" data-field="hour" required={chosen === null} bind:value={hour} onfocus={() => (chosen = null)} /> <span class="soft" data-what="day">{at ? dayWords(at, now) : ""}</span></label>
    {#if !pays}
      <fieldset data-what="limits">
        <legend>{M.limit.when}</legend>
        {#each limits as one (one)}
          <label><input type="radio" name="when" value={one} bind:group={chosen} /> {wordsOf(one)}</label>
        {:else}
          <span class="soft">{M.limit.none}</span>
        {/each}
      </fieldset>
    {/if}
    {#if !pays && chosen !== null}<p class="soft">{M.limit.needs}</p>{/if}
    <p class="soft">{H.needs}</p>
    {#if session.way === "terminal"}<p class="soft" data-what="terminal">{H.terminal}</p>{/if}
    {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
    <footer>
      <button type="button" data-control="quiet" data-do="cancel" onclick={close}>{M.cancel}</button>
      <button type="submit" data-control="main" data-do="save">{M.save}</button>
    </footer>
  </form>
</dialog>

<style>
  dialog {
    width: min(620px, calc(100vw - 40px));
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
  form {
    display: grid;
    gap: 10px;
    padding: 14px 16px;
  }
  h2,
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  h2 {
    font-size: 17px;
    font-weight: 600;
  }
  fieldset {
    display: grid;
    gap: 4px;
    margin: 0;
    padding: 0;
    border: 0;
  }
  textarea,
  input[type="time"] {
    padding: 5px 8px;
    border: 1px solid var(--field-line);
    border-radius: var(--f-small-corner);
    background: var(--field);
    color: var(--on-field, inherit);
    font: inherit;
  }
  textarea {
    resize: vertical;
  }
  .soft {
    color: var(--soft);
    font-size: 13px;
  }
  .problem {
    color: var(--bad);
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: var(--control-space);
  }
</style>
