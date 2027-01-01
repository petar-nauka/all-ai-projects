<!-- The list of the ready messages over the window. It is for the session that was in front when it was
  opened, and says so. Each row tells what a choice would do now, before it is pressed. -->
<script lang="ts">
  import { inForce } from "../../../../panels/keys/src/force.svelte";
  import { helperWords } from "../../../../panels/secret-use/src";
  import type { Project, Session } from "../desk";
  import { room } from "../room.svelte";
  import { isClaude } from "../talks";
  import { hours } from "./hours.svelte";
  import { messages } from "./messages.svelte";
  import { found, type Ready } from "./rules";
  import { several } from "./several.svelte";
  import { M } from "./words";

  let { project, session, marked = "", close }: { project?: Project; session?: Session; marked?: string; close: () => void } = $props();
  const head = $derived(project && session ? M.to(session.name, project.name) : M.page);

  let typed = $state("");
  let at = $state(0);
  let list = $state<HTMLElement>();
  let only = $state(false);
  const all = $derived(found(messages.ready, typed));
  const active = $derived(session && all[at]);
  const wayFor = (one: Ready, put = false) => messages.way(session!, one.text, one.sends && !put);
  const way = $derived(active && wayFor(active, only));
  /** Why it is not simply sent. His own choice needs no words. */
  const why = $derived.by(() => {
    if (!way || !("why" in way) || !way.why || way.why === "yours") return "";
    return way.why === "asks" && way.how === "put" ? M.why.asksTalk : M.why[way.why];
  });

  $effect(() => list?.children[at]?.scrollIntoView({ block: "nearest" }));

  // Once it is closed nothing says any more for whom it was: what is needed is taken before.
  function back() {
    const of = project?.id;
    close();
    if (of !== undefined && room.current?.id === of) void room.toFrontHalf();
  }

  function choose(one: Ready | undefined, put: boolean) {
    // It stays open and says why.
    if (!one || wayFor(one, put).how === "no") return;
    const to = session!;
    back();
    void messages.give(to, one.text, one.sends && !put);
  }

  function keys(e: KeyboardEvent) {
    only = e.shiftKey;
    const by = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (by && all.length) {
      e.preventDefault();
      at = (at + by + all.length) % all.length;
    } else if (e.key === "Enter" && !e.isComposing) {
      e.preventDefault();
      // A held key would answer the next thing that opens.
      if (!e.repeat) choose(active, e.shiftKey);
    }
  }

  function toSeveral() {
    const text = active?.text ?? messages.ready[0]?.text ?? M.firstText;
    close();
    several.begin(text);
  }

  const mayWait = $derived(!!session && (session.way === "conversation" || isClaude(session)));
  function atHour() {
    const box = { project: project!, session: session!, text: active?.text ?? "" };
    close();
    hours.box = box;
  }

  /** To the page of the helpers, with what was marked as the beginning of the task. */
  function askHelper() {
    const [of, text] = [project!.id, marked];
    close();
    room.toHelpers(of, text);
  }

  function edit() {
    close();
    room.toMessages();
  }

  const openDialog = (dialog: HTMLDialogElement) => dialog.showModal();
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog
  {@attach openDialog}
  data-what="messages"
  aria-label={head}
  onclose={back}
  onclick={(e) => e.target === e.currentTarget && back()}
  onkeyup={(e) => (only = e.shiftKey)}
>
  <div class="box">
    <h2>{head} {#if session && room.pays(session)}<strong>{M.several.pays}</strong>{/if}</h2>
    {#if session}
      <input
        type="text"
        role="combobox"
        aria-label={M.search}
        aria-expanded="true"
        aria-controls="messages-found"
        aria-activedescendant={active && `message-${at}`}
        aria-describedby="messages-why"
        placeholder={M.search}
        autocomplete="off"
        spellcheck="false"
        bind:value={typed}
        oninput={() => (at = 0)}
        onkeydown={keys}
      />
      <ul id="messages-found" role="listbox" aria-label={M.page} bind:this={list}>
        {#each all as one, i (one)}
          {const does = $derived(wayFor(one, only).how)}
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <li id={`message-${i}`} role="option" aria-selected={i === at} data-how={does} onclick={(e) => choose(one, e.shiftKey)}>
            <span><b>{one.name}</b> <em>{M.how[does]}</em></span>
            <small>{one.text}</small>
          </li>
        {/each}
      </ul>
      {#if !all.length}<p>{messages.ready.length ? M.noneFound : M.none}</p>{/if}
      <p class="why" id="messages-why" role="status">{why}</p>
    {:else}
      <p>{M.empty}</p>
    {/if}
    <footer>
      {#if session}<span class="soft">{M.keys}</span>{/if}
      <button data-control="quiet" data-do="to-several" onclick={toSeveral}>{M.toSeveral}</button>
      {#if session}
        <button data-control="quiet" data-do="at-hour" disabled={!mayWait} title={mayWait ? undefined : M.hour.codex} onclick={atHour}>{M.hour.open}</button>
      {/if}
      {#if session && project}<button data-control="quiet" data-do="ask-helper" onclick={askHelper}>{helperWords.ask.title}…</button>{/if}
      <button data-control="quiet" data-do="edit-messages" onclick={edit}>{M.edit}</button>
    </footer>
  </div>
</dialog>

<style>
  dialog {
    width: min(620px, calc(100vw - 40px));
    margin: 12vh auto auto;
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
  }
  h2 {
    margin: 0;
    padding: 10px 16px 0;
    overflow-wrap: anywhere;
    color: var(--soft);
    font-size: 13px;
    font-weight: 600;
  }
  input {
    padding: 8px 16px 12px;
    border: 0;
    border-bottom: 1px solid var(--float-line);
    background: none;
    color: inherit;
    font-size: 17px;
    outline: none;
  }
  ul {
    margin: 0;
    padding: 6px;
    max-height: 46vh;
    overflow: auto;
    list-style: none;
  }
  li {
    display: grid;
    padding: 7px 10px;
    border-radius: var(--f-small-corner);
    cursor: pointer;
  }
  li[aria-selected="true"] {
    background: var(--chosen-focus);
    color: var(--on-chosen-focus);
    box-shadow: inset 3px 0 var(--accent);
  }
  li:hover:not([aria-selected="true"]) {
    background: var(--hover);
  }
  li span {
    display: flex;
    gap: 12px;
    justify-content: space-between;
  }
  b {
    min-width: 0;
    overflow-wrap: anywhere;
    font-weight: 600;
  }
  em {
    flex: none;
    font-style: normal;
  }
  em,
  small,
  .soft {
    color: var(--soft);
  }
  li[aria-selected="true"] :is(em, small) {
    color: inherit;
  }
  small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  p {
    margin: 0;
    padding: 4px 16px 10px;
  }
  .why:empty {
    display: none;
  }
  footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--control-space);
    padding: 8px 16px 10px;
    border-top: 1px solid var(--float-line);
    font-size: 13px;
  }
</style>
