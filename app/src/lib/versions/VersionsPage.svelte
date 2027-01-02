<!-- „Версии“ of a project: keeping, the list of what is kept, and the way back. Nothing is removed by itself, and no
  file is changed without the list that stands before the press. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import BeforeBack from "./BeforeBack.svelte";
  import { VersionsDesk } from "./desk.svelte";
  import LeftOut from "./LeftOut.svelte";
  import { type About, type Left, named, ofCopy, ofHis, saidOf, type Settled, sizeOf, troubleOf } from "./versions";
  import { hourOf, nameOf, V } from "./words";

  interface Given {
    project: { number: number; name: string };
    back: { words: string; go: () => void };
    /** The sessions of the project that run: a text can go into the field of each. He sends it. */
    sessions: { id: string; name: string }[];
    give: (session: string, text: string) => unknown;
  }
  let { project, back, sessions, give }: Given = $props();

  // svelte-ignore state_referenced_locally: the page is made anew for another project
  const desk = new VersionsDesk(project.number);
  const listed = $derived(desk.seen?.listed);
  const his = $derived(ofHis(listed?.versions ?? [], desk.seen?.ofCopies ?? []));
  const settledSaid = ({ how, taking }: Settled) => (taking === null ? V.settled[how] : V.settledTaking[how](taking));
  const busy = $derived(!!desk.doing || !!desk.seen?.busy);
  /** The version of which is asked whether it is removed, and the one whose left files are seen. */
  let sure = $state<number | null>(null);
  let open = $state<number | null>(null);
  let left = $state.raw<Left[] | string>([]);

  onMount(() => void desk.read());

  const progress = $derived.by(() => {
    const { step, doing } = desk;
    if (!step) return V.begins;
    const say = step.packs ? V.packs : doing === "keep" ? V.reads : V.compares;
    return say(sizeOf(step.done), sizeOf(step.all));
  });

  async function see(version: number) {
    open = open === version ? null : version;
    left = [];
    if (open === null) return;
    try {
      const all = await desk.left(version);
      if (open === version) left = all.length ? all : V.allIn;
    } catch (e) {
      if (open === version) left = saidOf(troubleOf(e));
    }
  }
  async function compare(about: About) {
    await desk.compare(about);
    await tick();
    document.querySelector<HTMLElement>(".versions [data-what=before-back] h2")?.focus();
  }
  function remove(number: number) {
    sure = null;
    void desk.remove(number, (freed) => V.removed(sizeOf(freed)));
  }
  /** While the files are put back nothing else in the window can be pressed, and no session written to. */
  const modal = (dialog: HTMLDialogElement) => {
    dialog.showModal();
    return () => dialog.close();
  };
</script>

{#snippet going()}
  <div data-what="progress">
    <p role="status">{progress}</p>
    <progress max={desk.step?.all || 1} value={desk.step ? desk.step.done : undefined} aria-label={progress}></progress>
  </div>
{/snippet}

{#snippet erase(number: number, name: string, frees: number)}
  {#if sure === number}
    <div class="row" data-what="sure">
      <p class="sure">{V.removeSure(name)} {#if frees}{V.frees(sizeOf(frees))}{/if}</p>
      <button data-control="main" data-do="remove-yes" disabled={busy} onclick={() => remove(number)}>{V.removeYes}</button>
      <button data-control="quiet" data-do="remove-no" onclick={() => (sure = null)}>{V.cancel}</button>
    </div>
  {/if}
{/snippet}

<div class="page versions" data-what="versions">
  <header>
    <button data-control="quiet" data-do="back" onclick={back.go}>{back.words}</button>
    <h1>{V.title(project.name)}</h1>
    <p class="soft">{V.about} {V.notBackup}</p>
  </header>

  {#if desk.failed}<p class="bad" role="alert" data-what="not-read">{desk.failed}</p>{/if}
  {#if desk.seen?.settled}<p class="warn" role="status" data-what="settled">{settledSaid(desk.seen.settled)}</p>{/if}
  {#if desk.seen?.trouble}
    <div class="block" data-what="trouble">
      {#if desk.seen.half}<p class="bad" role="alert">{V.stopped.title}</p>{/if}
      <p class={{ bad: !desk.seen.half }} role={desk.seen.half ? undefined : "alert"}>{saidOf(desk.seen.trouble)}</p>
      {#if desk.seen.half}
        <div class="row">
          <button data-control="main" data-do="again" disabled={busy} onclick={() => desk.read()}>{V.again}</button>
          <button data-control="quiet" data-do="leave" disabled={busy} onclick={() => desk.leave(null)}>{V.stopped.leave}</button>
        </div>
      {/if}
    </div>
  {/if}
  {#if desk.said}<p class={{ bad: desk.said.bad }} role={desk.said.bad ? "alert" : "status"} data-said>{desk.said.words}</p>{/if}

  {#if desk.seen?.stopped}
    {const stopped = $derived(desk.seen.stopped)}
    <section class="block" data-what="stopped">
      <p class="bad" role="alert">{stopped.taking ? V.stopped.titleTaking(stopped.taking) : V.stopped.title}</p>
      {#if stopped.paths.length}<p>{V.stopped.paths(named(stopped.paths))}</p>{/if}
      {#if stopped.commit}<p>{V.stopped.commit}</p>{/if}
      <p>{V.stopped.choose}</p>
      <div class="row">
        {#if desk.byNumber(stopped.before)}<button data-control="main" data-do="as-before" disabled={busy} onclick={() => desk.leave(stopped.before)}>{V.stopped.before}</button>{/if}
        {#if !stopped.taking && desk.byNumber(stopped.version)}<button data-control="quiet" data-do="finish" disabled={busy} onclick={() => desk.leave(stopped.version)}>{V.stopped.finish}</button>{/if}
        <button data-control="quiet" data-do="leave" disabled={busy} onclick={() => desk.leave(null)}>{V.stopped.leave}</button>
      </div>
    </section>
  {/if}

  {#if desk.seen?.busy && !desk.doing}
    <div class="block" data-what="busy">
      <p role="status">{V.trouble.busy}</p>
      <div class="row"><button data-control="quiet" data-do="again" onclick={() => desk.read()}>{V.again}</button></div>
    </div>
  {/if}
  {#if desk.half}
    {const [first = "", second = ""] = $derived(desk.half.map(nameOf))}
    <div class="block" data-what="half">
      <p class="bad">{second ? V.stopped.half(first, second) : V.stopped.halfOne(first)}</p>
      <div class="row"><button data-control="quiet" data-do="lets" disabled={busy} onclick={desk.lets}>{V.stopped.leave}</button></div>
    </div>
  {/if}

  {#if desk.went}
    {const { went, name } = $derived(desk.went)}
    {const before = $derived(desk.byNumber(went.before))}
    <section class="block" role="status" data-what="went">
      <p><strong>{V.went(name)}</strong> {V.wentCounts(went.changed, went.gone, went.come)}</p>
      {#if went.rest}<p>{V.rest}</p>{/if}
      {#if sessions.length}<p class="soft">{V.tellAbout}</p>{/if}
      <div class="row">
        {#if before}<button data-control="quiet" data-do="undo" disabled={busy} onclick={() => compare(before)}>{V.undo}</button>{/if}
        {#each sessions as one (one.id)}
          <button data-control="quiet" data-do="tell" data-session-to={one.id} onclick={() => give(one.id, V.toSession(name))}>{V.tell(one.name)}</button>
        {/each}
      </div>
    </section>
  {/if}

  {#if desk.doing === "keep" || desk.doing === "compare"}
    <section class="block">
      {@render going()}
      <div class="row"><button data-control="quiet" data-do="stop" onclick={desk.stop}>{V.stop}</button></div>
    </section>
  {:else if desk.to}
    <BeforeBack {desk} />
  {:else if listed && !desk.seen?.half}
    <form class="block" onsubmit={(e) => (e.preventDefault(), void desk.keep())}>
      <label for="version-name">{V.name}</label>
      <div class="row">
        <input id="version-name" type="text" maxlength="120" autocomplete="off" placeholder={V.nameHint} disabled={busy} bind:value={desk.name} />
        <button type="submit" data-control="main" data-do="keep" disabled={busy}>{V.keep}</button>
      </div>
      {#if desk.asks}
        <div data-what="asks">
          <p role="alert">{saidOf(desk.asks.trouble)}</p>
          <div class="row">
            <button type="button" data-control="main" data-do="keep-yes" disabled={busy} onclick={() => desk.keep(desk.asks!.without, desk.asks!.much)}>{desk.asks.trouble.state === "refused" && desk.asks.trouble.why.state === "much" ? V.muchYes : V.without}</button>
            <button type="button" data-control="quiet" data-do="keep-no" onclick={() => (desk.asks = null)}>{V.cancel}</button>
          </div>
        </div>
      {/if}
    </form>
    {#if desk.done}
      {const { done, name } = $derived(desk.done)}
      <section class="block" role="status" data-what="kept">
        <p><strong>{V.kept(name, done.files)}</strong></p>
        {#if done.moved.length}<p>{V.moved(named(done.moved))}</p>{/if}
        {#if done.perhaps.length}<p>{V.perhaps(named(done.perhaps))}</p>{/if}
        {#if done.left.length}
          <p>{V.notKept}</p>
          <LeftOut left={done.left} />
        {/if}
        <p class="soft">{V.inCode}</p>
      </section>
    {/if}
    {#if his.length || listed.damaged.length}
      <ul class="all">
        {#each his as one (one.number)}
          <li data-version={one.number} data-kind={one.kind.is}>
            <p><strong>{nameOf(one)}</strong></p>
            <p class="soft">{[hourOf(one.number), V.files(one.files), sizeOf(one.bytes), one.branch && V.branch(one.branch)].filter(Boolean).join(" · ")}</p>
            <div class="row">
              {#if !ofCopy(one)}<button data-control="main" data-do="compare" disabled={busy} onclick={() => compare(one)}>{V.back}</button>{/if}
              <button data-control="quiet" data-do="left" aria-expanded={open === one.number} onclick={() => see(one.number)}>{V.whatLeft}</button>
              <button data-control="quiet" data-do="remove" disabled={busy} onclick={() => (sure = one.number)}>{V.remove}</button>
            </div>
            {#if ofCopy(one)}<p class="soft">{V.leftOfCopy}</p>{/if}
            {#if open === one.number}{#if typeof left === "string"}<p class="soft">{left}</p>{:else}<LeftOut {left} />{/if}{/if}
            {@render erase(one.number, nameOf(one), one.frees)}
          </li>
        {/each}
        {#each listed.damaged as number (number)}
          <li data-version={number} data-kind="damaged">
            <p class="bad">{V.damagedOne(hourOf(number))}</p>
            <div class="row"><button data-control="quiet" data-do="remove" disabled={busy} onclick={() => (sure = number)}>{V.remove}</button></div>
            {@render erase(number, V.damagedOne(hourOf(number)), 0)}
          </li>
        {/each}
      </ul>
      <p class="soft">{V.takes(sizeOf(listed.bytes))} {#if listed.damaged.length}{V.damaged(listed.damaged.length)}{/if}</p>
    {:else}
      <p data-what="empty">{V.empty}</p>
    {/if}
  {/if}
</div>

{#if desk.doing === "back"}
  <dialog {@attach modal} oncancel={(e) => e.preventDefault()} aria-labelledby="version-works" data-what="works">
    <h2 id="version-works">{V.works}</h2>
    {@render going()}
    <p class="soft">{V.worksAbout}</p>
  </dialog>
{/if}

<style>
  .page {
    max-width: 980px;
    margin: 0 auto;
    padding: 24px;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 16px;
  }
  h1 {
    margin: 14px 0 4px;
    font-size: 24px;
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  h2 {
    margin: 0 0 10px;
    font-size: 18px;
    font-weight: 600;
  }
  p {
    margin: 0;
    overflow-wrap: anywhere;
    font-variant-numeric: tabular-nums;
  }
  .block,
  .all > li {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
    padding: 12px 16px;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  .all {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 10px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  input {
    flex: 1 1 260px;
    min-width: 0;
    padding: 5px 8px;
    border: 1px solid var(--field-line);
    border-radius: var(--f-small-corner);
    background: var(--field);
    color: var(--on-field, inherit);
  }
  progress {
    width: 100%;
    accent-color: var(--accent);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px var(--control-space);
  }
  .sure {
    flex: 1 1 260px;
  }
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  .bad {
    color: var(--bad);
  }
  .warn {
    padding-inline-start: 10px;
    border-inline-start: 3px solid var(--wait);
  }
</style>
