<!-- The sessions of the open project side by side, under the row of the projects: a tab for each
  one that is not closed and for each plain terminal, the list of the closed, and a sign for
  each program that can begin a new one. What a press here asks hangs from its tab. -->
<script lang="ts">
  import { SessionMark } from "desk-overview-panel";
  import { tick, type Snippet, untrack } from "svelte";
  import { inForce } from "../../../panels/keys/src/force.svelte";
  import { fromHere } from "../../../panels/keys/src/late";
  import Sign from "../../../theme/signs/Sign.svelte";
  import AllowedMark from "./AllowedMark.svelte";
  import { accountName, conversation, programAndAccount, type Project, type Session } from "./desk";
  import { held } from "./held";
  import { look as chosenLook } from "./look.svelte";
  import { markWords, stateOf, waitsForUser } from "./marks";
  import { hours } from "./messages/hours.svelte";
  import { messages } from "./messages/messages.svelte";
  import { clock } from "./messages/when";
  import { M } from "./messages/words";
  import { PROGRAMS, type Program, signOfProgram } from "./programs";
  import { warningOf } from "./second";
  import { room, type Tab } from "./room.svelte";
  import RowEnd from "./RowEnd.svelte";
  import { Q } from "./sessionWords";
  import { isClaude, isOpenCode, requests, runs, talkStanding, waits } from "./talks";
  import { isPlainLive, plainStanding, standing } from "./terminals";

  /** `end` stands at the right end, after the signs. */
  let { project, end }: { project: Project; end: Snippet } = $props();

  /** A tab is never narrower, so whether all of them fit is known without a look at the page. */
  const LEAST = 168;
  /** Of the one in front: it has one more button, and its name is whole in each look. */
  const FRONT = 172;
  /** Of a tab whose words are all seen, and of what stands after the tabs when it has its words. */
  const USUAL = 210;
  const REST = 740;

  let row: HTMLElement;
  /** The room for the tabs together with the numbers at both ends. */
  let width = $state(0);
  let all = $state(0);
  /** Which tabs are out of sight, by place. */
  let out = $state.raw<{ left: string[]; right: string[] }>({ left: [], right: [] });
  let menu = $state.raw<{ tab: Tab; x: number; y: number } | null>(null);
  let closedAt = $state.raw<{ x: number; y: number } | null>(null);
  let asking = $state.raw<{ what: "close" | "fresh" | "remove"; tab: string; session: number | null; warning: string; x: number; y: number } | null>(null);
  /** The place of the tab whose name is written now. */
  let renaming = $state<string | null>(null);
  let name = $state("");
  let problem = $state("");
  let working = $state(false);

  const tabs = $derived(room.tabsOf(project));
  const front = $derived(room.tabOf(project));
  /** The two that are on the page, when there are two. */
  const halves = $derived(room.seesTwo(project) ? room.halvesOf(project.id) : undefined);
  const sideOf = (place: string) => (halves?.left === place ? "left" : halves?.right === place ? "right" : null);
  const closed = $derived(project.sessions.filter((s) => s.closed));
  const tight = $derived((tabs.length - 1) * LEAST + FRONT > width);
  /** By how many tabs there are and not by their width, so that the signs do not come and go. */
  const wordy = $derived(all - tabs.length * USUAL > REST);
  const last = $derived(room.lastProgram(project));

  const waiting = (place: string) => {
    const session = tabs.find((t) => t.place === place)?.session;
    return !!session && waitsForUser(session.id);
  };
  const ends = $derived(
    (["left", "right"] as const).map((side) => ({
      side,
      count: out[side].length,
      waits: out[side].filter(waiting),
    })),
  );

  const tabAt = (place: string) => row?.querySelector<HTMLElement>(`[data-at="${place}"]`);

  function look() {
    if (!row) return;
    const [left, right] = [[], []] as [string[], string[]];
    for (const tab of row.querySelectorAll<HTMLElement>("[data-at]")) {
      const middle = tab.offsetLeft + tab.offsetWidth / 2 - row.scrollLeft;
      if (middle < 0) left.push(tab.dataset.at!);
      else if (middle > row.clientWidth) right.push(tab.dataset.at!);
    }
    if (`${left}|${right}` !== `${out.left}|${out.right}`) out = { left, right };
  }

  $effect(() => {
    void tabs;
    void width;
    void tight;
    void tick().then(look);
  });

  // The chosen tab is in sight, also when it was chosen by a key or from the overview,
  // when it moves among the others, and when something beside the row leaves another room for it.
  const nth = $derived(tabs.findIndex((t) => t.place === front));
  $effect(() => {
    void [tight, width, nth, chosenLook.forms];
    const place = front;
    if (place) void tick().then(() => tabAt(place)?.scrollIntoView({ block: "nearest", inline: "nearest" }));
  });

  function wheel(e: WheelEvent) {
    if (!e.deltaX) row.scrollLeft += e.deltaY;
  }

  /** The nearest one that waits there is shown; without one the row only moves. */
  function toward(side: "left" | "right") {
    const all = out[side].filter(waiting);
    const place = side === "left" ? all.at(-1) : all[0];
    const tab = tabs.find((t) => t.place === place);
    if (tab) return room.openTab(project, tab);
    row.scrollBy({ left: (side === "left" ? -0.8 : 0.8) * row.clientWidth });
  }

  /** Without a program it is the one used last. */
  async function begin(program?: Program, e?: MouseEvent) {
    // The second press of a double one would make a second session.
    if (working || (e && e.detail > 1)) return;
    working = true;
    [problem, asking] = ["", null];
    problem = await room.begin(project, program);
    working = false;
  }

  function open(tab: Tab) {
    [problem, asking] = ["", null];
    room.openTab(project, tab);
  }

  function step(by: 1 | -1) {
    if (!tabs.length) return;
    const at = tabs.findIndex((t) => t.place === front);
    open(tabs[at < 0 ? (by > 0 ? 0 : tabs.length - 1) : (at + by + tabs.length) % tabs.length]!);
  }

  /** What a menu or a list hangs from: its lower left corner. */
  function under(e: HTMLElement) {
    const { left, bottom } = e.getBoundingClientRect();
    return { x: left, y: bottom + 2 };
  }

  function openMenu(tab: Tab, at = under(tabAt(tab.place)!)) {
    closedAt = null;
    menu = { tab, ...at };
  }

  // A press on the button of an open box closes it on its way down, and must not open it again.
  let wasOpen = false;
  function toggle(open: boolean, show: () => void) {
    if (!wasOpen && !open) show();
    wasOpen = false;
  }

  /** Puts a box where it was asked for, inside the window, with the keyboard on its first button
   * or on the one that changes nothing. */
  const box = (x: number, y: number, close: () => void) => (e: HTMLElement) => {
    e.showPopover();
    e.style.left = `${Math.max(4, Math.min(x, innerWidth - e.offsetWidth - 4))}px`;
    e.style.top = `${Math.max(4, Math.min(y, innerHeight - e.offsetHeight - 4))}px`;
    (e.querySelector<HTMLElement>("[data-do=no]") ?? e.querySelector("button"))?.focus();
    const closes = (t: Event) => (t as ToggleEvent).newState === "closed" && close();
    e.addEventListener("toggle", closes);
    return () => e.removeEventListener("toggle", closes);
  };

  function boxKeys(e: KeyboardEvent) {
    const all = [...(e.currentTarget as HTMLElement).querySelectorAll("button")];
    const at = all.indexOf(document.activeElement as HTMLButtonElement);
    const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: -1 }[e.key];
    if (to === undefined) return;
    e.preventDefault();
    all.at(to % all.length)?.focus();
  }

  /** The keyboard goes back to where it was, and then the choice is carried out. What it is about
   * is given with it: the box that knows it is gone by then. */
  function choose<T>(e: MouseEvent, about: T, what: (about: T) => unknown) {
    (e.currentTarget as HTMLElement).closest<HTMLElement>("[popover]")?.hidePopover();
    menu = closedAt = null;
    void what(about);
  }

  const lead = (s: Session) => room.changeSession(project.id, s.lead ? "notLead" : "lead", s.id);
  const otherWay = (s: Session) => room.changeWay(project.id, s.id, s.way === "conversation" ? "terminal" : "conversation");
  const talkOf = (s: Session) => room.talks.get(s.id);
  /** Whether closing would cut something short. */
  function live(tab: Tab): boolean {
    if (tab.plain) return isPlainLive(tab.plain);
    return room.live.has(tab.session.id) || room.visits.has(tab.session.id) || room.cuts(tab.session);
  }
  /** The server of a conversation runs also when no turn works. */
  function process(tab: Tab): boolean {
    const talk = tab.session && talkOf(tab.session);
    return live(tab) || (talk !== undefined && runs(talk));
  }
  /** Nothing ends by the other way, but for Claude Code at rest: its terminal goes on with the same
   * conversation, so it ends here first. */
  const turns = (tab: Tab) => !(tab.session && isClaude(tab.session) && tab.session.way === "conversation" ? live(tab) : process(tab));

  /** `known`: what is said of a second program in it, when that was asked already. */
  function ask(what: "close" | "fresh" | "remove", tab: { place: string; session?: Session }, known?: string) {
    problem = "";
    if (known === undefined)
      void warningOf(tab.place).then((warning) => {
        if (warning && asking?.tab === tab.place && asking.what === what) asking = { ...asking, warning };
      });
    const from = tabAt(tab.place) ?? document.querySelector<HTMLElement>("[data-do=closed]");
    asking = { what, tab: tab.place, session: tab.session?.id ?? null, warning: known ?? "", ...(from ? under(from) : { x: 0, y: 0 }) };
  }

  // The view of a session has the button too, and the question hangs from the tab.
  $effect(() => {
    const id = room.wantsFresh;
    if (id === null) return;
    room.wantsFresh = null;
    const tab = untrack(() => tabs.find((t) => t.session?.id === id));
    if (tab) untrack(() => ask("fresh", tab));
  });

  /** The one beside it comes in its place, and the keyboard stays in the row: an Enter that is
   * still down would go into the other session. */
  async function leave(tab: Tab, how: () => Promise<void> | void) {
    const [id, may] = [project.id, fromHere()];
    const at = tabs.findIndex((t) => t.place === tab.place);
    const pair = room.halvesOf(project.id);
    // Of two side by side the other one stays; else the neighbour in the row comes.
    const other = pair && room.inHalves(project.id, tab.place) && tabs.find((t) => t.place === (pair.left === tab.place ? pair.right : pair.left));
    const beside = front === tab.place ? (other || (tabs[at + 1] ?? tabs[at - 1])) : undefined;
    await how();
    const presses = room.presses(id);
    // A new session that was asked for meanwhile comes to the front, and not the neighbour before it:
    // that would count as his later choice.
    if (await room.comes(id)) return;
    const now = room.projects.find((p) => p.id === id);
    if (!beside || !now || room.tabsOf(now).some((t) => t.place === tab.place)) return;
    // The Rust side chooses none in the place of a closed session: one that is there was chosen
    // meanwhile, and stays. After a plain terminal the one from before it is there by itself, so what
    // counts is whether he asked for a tab while a new session was awaited.
    const here = room.tabOf(now);
    if ((tab.session || room.presses(id) !== presses) && here && here !== beside.place) return;
    room.openTab(now, beside, false);
    await tick();
    if (room.current?.id === id && may()) tabAt(beside.place)?.querySelector<HTMLElement>("[role=tab]")?.focus();
  }

  /** The tabs whose program is asked about, before they close. */
  const looks = new Set<string>();
  async function close(tab: Tab, sure = false) {
    if (!sure && live(tab)) return ask("close", tab);
    // At rest nothing of its own is cut short, but a second program in it can work for others.
    if (!sure && process(tab)) {
      if (looks.has(tab.place)) return;
      looks.add(tab.place);
      const warning = await warningOf(tab.place).finally(() => looks.delete(tab.place));
      const now = tabs.find((t) => t.place === tab.place);
      if (!now) return;
      if (warning || live(now)) return ask("close", now, warning);
      tab = now;
    }
    void leave(tab, () => (tab.plain ? room.closePlain(tab.plain) : room.changeSession(project.id, "close", tab.session.id)));
  }

  async function answer(yes: boolean) {
    const now = asking;
    asking = null;
    const tab = tabs.find((t) => t.place === now?.tab);
    if (!yes || !now) return;
    if (now.what === "close") return tab && close(tab, true);
    if (now.session === null) return;
    const change = () => room.changeSession(project.id, now.what as "fresh" | "remove", now.session!);
    if (now.what === "remove" && tab) await leave(tab, change);
    else await change();
  }

  const asked = $derived(asking && project.sessions.find((s) => s.id === asking!.session));
  const askedTalk = $derived(asked && room.talks.get(asked.id));
  const askedBehind = $derived(asked ? room.behind(asked) : []);
  const askedRuns = $derived(
    !!asked && (room.live.has(asked.id) || room.visits.has(asked.id) || (askedTalk !== undefined && runs(askedTalk!))),
  );
  const plainAsked = $derived(tabs.find((t) => t.place === asking?.tab)?.plain);

  /** Counts the fields that were opened, so that an answer closes only its own. */
  let fields = 0;
  function rename(tab: Tab) {
    fields++;
    [name, problem, renaming] = [tab.name, "", tab.place];
  }

  async function finish(save: boolean, keyboard = true) {
    const [may, mine] = [fromHere(), fields];
    const tab = tabs.find((t) => t.place === renaming);
    problem = "";
    if (tab && save && name.trim() !== tab.name) {
      const was = tab.name;
      const why = tab.plain ? room.renamePlain(tab.place, name) : await room.renameSession(project.id, tab.session.id, name);
      // He has begun with another one before the answer: its field stays, with what he types in it.
      if (fields !== mine) return void (why && (problem = Q.keptItsName(was, why)));
      problem = why;
      // Left by a press elsewhere, it goes back to the name that it had.
      if (problem && keyboard) return;
    }
    renaming = null;
    if (!keyboard || !tab) return;
    await tick();
    if (may()) tabAt(tab.place)?.querySelector<HTMLElement>("[role=tab]")?.focus();
  }

  function nameKeys(e: KeyboardEvent) {
    if (e.key !== "Enter" && e.key !== "Escape") return;
    e.preventDefault();
    void finish(e.key === "Enter");
  }

  /** From its menu: at the right, or alone when it is one of the two. The menu was opened from the
   * row, so the keyboard goes back to the session in front. */
  function split(tab: Tab) {
    [problem, asking] = ["", null];
    if (room.inHalves(project.id, tab.place)) room.showOne(project, tab.place);
    else problem = room.showRight(project, tab);
    if (!problem) void room.toFrontHalf();
  }

  /** The key: two or one. A tab that has the keyboard in the row is the one that is meant. */
  function splitByKey() {
    [problem, asking, menu] = ["", null, null];
    if (room.halvesOf(project.id)) return split(tabs.find((t) => t.place === front)!);
    const at = document.activeElement?.closest<HTMLElement>(".sessions-row [data-at]")?.dataset.at;
    const tab = at !== front && tabs.find((t) => t.place === at);
    if (tab) return split(tab);
    problem = room.showTwo(project);
    if (!problem) void room.toFrontHalf();
  }

  const boxed = () => document.querySelector("dialog[open]") !== null;

  /** Taken before the terminal or the editor sees them. */
  function keys(e: KeyboardEvent) {
    const id = inForce.find(e);
    if (!id?.startsWith("sessions.") || boxed()) return;
    const number = Number(id.slice("sessions.".length));
    const chosen = tabs.find((t) => t.place === front);
    if (id === "sessions.next" || id === "sessions.previous") step(id === "sessions.next" ? 1 : -1);
    else if (number) {
      const tab = tabs[number - 1];
      if (tab) open(tab);
    } else if (id === "sessions.new") {
      if (!e.repeat) void begin();
    } else if (id === "sessions.menu") {
      if (chosen && !e.repeat) openMenu(chosen);
    } else if (id === "sessions.split") {
      if (!e.repeat) splitByKey();
    } else if (halves && (id === "sessions.left" || id === "sessions.right")) {
      if (!e.repeat) room.toHalf(project, id === "sessions.left" ? "left" : "right");
    } else return;
    e.preventDefault();
    e.stopPropagation();
  }

  /** The arrows go along the row; Enter or the space bar shows the tab. */
  function tabKeys(e: KeyboardEvent) {
    const by = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
    if (!by || e.ctrlKey) return;
    e.preventDefault();
    const all = [...row.querySelectorAll<HTMLElement>("[role=tab]")];
    const next = all[(all.indexOf(e.currentTarget as HTMLElement) + by + all.length) % all.length];
    next?.focus();
    next?.scrollIntoView({ block: "nearest", inline: "nearest" });
  }

  function titleOf(tab: Tab): string {
    const side = sideOf(tab.place);
    const where = side && `${Q.seen(Q[side])}${tab.place === front ? Q.withKeyboard : ""}`;
    if (tab.plain) return [Q.plain(tab.name), where].filter(Boolean).join("\n");
    const s = tab.session;
    return [
      `${s.name}${s.lead ? Q.isLead : ""}`,
      `${programAndAccount(s, room.profileLabel(s.profile))}${s.way === "conversation" ? Q.asTalk : isClaude(s) ? "" : Q.inTerminal}`,
      room.allowsAll(s) && Q.allAllowed,
      room.visits.has(s.id) ? Q.login : markWords(s.id),
      conversation(s),
      where,
    ]
      .filter(Boolean)
      .join("\n");
  }

  /** How the program stands, which the mark does not say. The trials read it. */
  const processOf = (s: Session) => (s.way === "conversation" ? talkStanding(talkOf(s)) : standing(room.terminals.get(s.id)));

  const signTitle = (p: (typeof PROGRAMS)[number]) => {
    const words = p.id === "terminal" ? Q.newTerminal : Q.newWith(p.id === "opencode" ? p.name.charAt(0).toLowerCase() + p.name.slice(1) : p.name);
    return p.id === last ? inForce.keys.title("sessions.new", words) : words;
  };

  const edit = (field: HTMLInputElement) => (field.focus(), field.select());
</script>

<svelte:window onkeydowncapture={keys} onresize={() => (menu = closedAt = asking = null)} />

<div class="sessions-row" bind:clientWidth={all}>
  <div class="fits" bind:clientWidth={width} {@attach held("[data-at]")}>
    {#if tight}<RowEnd side="left" hidden={ends[0]!.count} waits={ends[0]!.waits.length} press={() => toward("left")} />{/if}
    <!-- svelte-ignore a11y_interactive_supports_focus (the tabs in it take the keyboard) -->
    <div class="row" role="tablist" aria-label={Q.row} bind:this={row} onscroll={look} onwheel={wheel}>
      {#each tabs as tab, i (tab.place)}
        {const s = $derived(tab.session)}
        {const chosen = $derived(tab.place === front)}
        {const side = $derived(sideOf(tab.place))}
        <div
          class={["tab", { chosen, beside: side && !chosen, waits: s && waitsForUser(s.id) }]}
          role="presentation"
          data-at={tab.place}
          data-session={s?.id}
          data-place={tab.plain?.place}
          data-side={side}
          data-how={s && stateOf(s.id)}
          data-stands={s && `${processOf(s)} · ${conversation(s)}`}
          title={titleOf(tab)}
          oncontextmenu={(e) => {
            if (e.target instanceof HTMLInputElement) return;
            e.preventDefault();
            // From the keyboard it has no place of its own.
            openMenu(tab, e.button === 2 ? { x: e.clientX, y: e.clientY } : undefined);
          }}
        >
          {#if renaming === tab.place}
            <input
              name="session-name"
              aria-label={s ? Q.sessionName : Q.terminalName}
              maxlength="80"
              bind:value={name}
              onkeydown={nameKeys}
              onblur={() => finish(true, false)}
              {@attach edit}
            />
          {:else}
            <!-- In a row that can be scrolled the browser takes a press of the middle button for itself. -->
            <button
              class="what"
              role="tab"
              aria-selected={chosen}
              aria-controls="session"
              aria-keyshortcuts={i < 9 ? inForce.keys.aria(`sessions.${i + 1}`) : undefined}
              onclick={() => open(tab)}
              onmousedown={(e) => e.button === 1 && e.preventDefault()}
              onauxclick={(e) => e.button === 1 && e.detail < 2 && close(tab)}
              onkeydown={tabKeys}
            >
              <span class="first">
                <Sign name={signOfProgram(s ? s.program : "PowerShell")} size={15} />
                {#if side}<span class={["where", side]} role="img" aria-label={`${Q[side]}${chosen ? Q.withKeyboard : ""}`}></span>{/if}
                <span class="name" data-name={tab.name}>{tab.name}</span>
                {#if s?.lead}<span class="lead"><Sign name="lead" size={12} />{Q.lead}</span>{/if}
                {#if s && room.allowsAll(s)}<AllowedMark />{/if}
                {#if s && hours.all.has(s.id)}<span class="lead" data-what="hour">{clock(hours.all.get(s.id)!.at)}{hours.all.get(s.id)!.why ? "?" : ""}</span>{/if}
              </span>
              <span class="second">
                {#if s}
                  <span class="account">{accountName(room.profileLabel(s.profile))}</span>
                  {#if room.visits.has(s.id)}
                    <span class="login" data-what="login-mark"><Sign name="login" size={12} />{Q.login}</span>
                  {:else}
                    <SessionMark session={s.id} />
                  {/if}
                {:else if tab.plain}
                  <span class="account">{Q.noAccount}</span>
                  <span class={{ live: isPlainLive(tab.plain) }}>{plainStanding(tab.plain)}</span>
                {/if}
              </span>
            </button>
          {/if}
          {#if chosen}
            <button
              class="more"
              data-control="sign"
              data-do="tab-menu"
              aria-haspopup="menu"
              aria-expanded={menu?.tab.place === tab.place}
              aria-label={Q.menuOf(tab.name)}
              title={inForce.keys.title("sessions.menu", Q.menu)}
              onpointerdown={() => (wasOpen = !!menu)}
              onclick={() => toggle(!!menu, () => openMenu(tab))}><Sign name="menu" /></button
            >
          {/if}
          {#if renaming !== tab.place}
            <!-- After it the next tab may stand under the mouse: the second press of two closes nothing. -->
            <button
              class="shut"
              data-control="sign"
              data-do="close-tab"
              aria-label={Q.closeOf(tab.name)}
              title={s ? Q.closeStays : Q.close}
              onclick={(e) => e.detail < 2 && close(tab)}><Sign name="close" /></button
            >
          {/if}
        </div>
      {/each}
    </div>
    {#if tight}<RowEnd side="right" hidden={ends[1]!.count} waits={ends[1]!.waits.length} press={() => toward("right")} />{/if}
  </div>
  {#if closed.length}
    <button
      class="other"
      data-control="quiet"
      data-do="closed"
      aria-haspopup="dialog"
      aria-expanded={!!closedAt}
      title={Q.closedOnes}
      aria-label={Q.closedCount(closed.length)}
      onpointerdown={() => (wasOpen = !!closedAt)}
      onclick={(e) => {
        const at = under(e.currentTarget);
        toggle(!!closedAt, () => (closedAt = at));
      }}
    >
      <Sign name="closed" /><span class="word">{Q.closed}</span> <span data-what="closed">{closed.length}</span>
    </button>
  {/if}
  <div class={["signs", { wordy }]} role="group" aria-label={Q.newOne}>
    {#if wordy}<span class="plus" aria-hidden="true">+</span>{/if}
    {#each PROGRAMS as p (p.id)}
      <button
        data-control={wordy ? "quiet" : "sign"}
        data-new={p.id}
        title={signTitle(p)}
        aria-label={signTitle(p)}
        disabled={working}
        onclick={(e) => begin(p.id, e)}><Sign name={p.sign} />{#if wordy}<span>{p.name}</span>{/if}</button
      >
    {/each}
  </div>
  {@render end()}
</div>

{#if problem}
  <p class="strip bad" role="alert" data-what="row-problem">
    <span>{problem}</span>
    <button data-control="quiet" onclick={() => (problem = "")}>{Q.ok}</button>
  </p>
{/if}

{#if menu}
  {const { tab, x, y } = $derived(menu)}
  {const s = $derived(tab.session)}
  <!-- svelte-ignore a11y_interactive_supports_focus -->
  <div class="box" popover="auto" role="menu" aria-label={Q.menuOf(tab.name)} onkeydown={boxKeys} {@attach box(x, y, () => (menu = null))}>
    <button role="menuitem" data-do="rename" onclick={(e) => choose(e, tab, rename)}>{Q.rename}</button>
    {#if s}
      <button role="menuitem" data-do="lead" onclick={(e) => choose(e, s, lead)}>
        {s.lead ? Q.noLead : Q.makeLead}
      </button>
      {#if turns(tab) && !isOpenCode(s)}
        <button
          role="menuitem"
          data-do="way"
          onclick={(e) => choose(e, s, otherWay)}
        >
          {s.way === "conversation" ? Q.toTerminal : isClaude(s) ? Q.toTalkTrial : Q.toTalk}
          {#if s.way === "terminal" && s.conversation === "in-the-program"}
            <small>{Q.fromBeginning(s.program)}</small>
          {:else if s.way === "conversation" && isClaude(s) && s.conversation !== "none"}
            <small>{Q.sameInTerminal}</small>
          {/if}
        </button>
      {/if}
      {#if s.conversation !== "none" && !live(tab) && talkOf(s) === undefined}
        <button role="menuitem" data-do="fresh" onclick={(e) => choose(e, tab, (t) => ask("fresh", t))}>{Q.fresh}</button>
      {/if}
    {/if}
    {#if s}
      <button role="menuitem" data-do="message" onclick={(e) => choose(e, s, (s) => messages.open(project, s))}>
        {M.ready} {#if inForce.keys.shown("messages.menu")}<kbd>{inForce.keys.shown("messages.menu")}</kbd>{/if}
      </button>
    {/if}
    <button role="menuitem" data-do="beside" onclick={(e) => choose(e, tab, split)}>
      {room.inHalves(project.id, tab.place) ? Q.onlyThis : Q.onRight} {#if inForce.keys.shown("sessions.split")}<kbd>{inForce.keys.shown("sessions.split")}</kbd>{/if}
    </button>
    <hr />
    <button role="menuitem" data-do="close" onclick={(e) => choose(e, tab, (t) => close(t))}>{s ? Q.closeStays : Q.close}</button>
    {#if s}<button role="menuitem" class="bad" data-do="ask" onclick={(e) => choose(e, tab, (t) => ask("remove", t))}>{Q.removeForGood}</button>{/if}
  </div>
{/if}

{#if asking && (asked || plainAsked)}
  {#key `${asking.what} ${asking.tab}`}
    <div
      class="box ask"
      popover="auto"
      role="alertdialog"
      aria-label={plainAsked ? Q.ask.ofTerminal : Q.ask.ofSession}
      {@attach box(asking.x, asking.y, () => (asking = null))}
    >
      <p>
        <b>{asked?.name ?? plainAsked?.name}:</b>
        {#if plainAsked}
          {Q.ask.plain}
        {:else if asking.what === "close" && askedTalk}
          {waits(askedTalk) ? Q.ask.waits(requests(waits(askedTalk))) : askedTalk.turn ? Q.ask.works(asked?.program ?? "") : askedBehind.length ? Q.ask.waits(askedBehind.join(", ")) : ""} {Q.ask.closeTalk(asked?.program ?? "")}
        {:else if asking.what === "close"}
          {Q.ask.close}
        {:else if asking.what === "fresh"}
          {Q.ask.fresh(asked?.program ?? "")}{#if asked?.way === "conversation"}{" "}{Q.ask.unsent}{/if}
        {:else}
          {Q.ask.remove(askedRuns)}
          {Q.ask.removes(asked?.program ?? "")}{#if asked?.way === "conversation"}{" "}{Q.ask.unsent}{/if}
        {/if}
      </p>
      {#if asking.warning}<p data-what="warning"><b>{asking.warning}</b></p>{/if}
      <div class="buttons">
        <button data-control="main" data-tone="danger" data-do={asking.what === "remove" ? "remove" : "yes"} onclick={() => answer(true)}>
          {Q.ask.yes[asking.what]}
        </button>
        <button data-control="quiet" data-do="no" onclick={() => answer(false)}>{Q.cancel}</button>
      </div>
    </div>
  {/key}
{/if}

{#if closedAt}
  <div class="box closed" popover="auto" role="dialog" aria-label={Q.closedOnes} {@attach box(closedAt.x, closedAt.y, () => (closedAt = null))}>
    <ul aria-label={Q.closedOnes}>
      {#each closed as s (s.id)}
        <li data-session={s.id}>
          <Sign name={signOfProgram(s.program)} size={15} />
          <span class="name">{s.name}</span>
          {#if s.lead}<span class="lead"><Sign name="lead" size={12} />{Q.lead}</span>{/if}
          <span class="soft">{programAndAccount(s, room.profileLabel(s.profile))}</span>
          <button data-control="quiet" data-do="reopen" onclick={(e) => choose(e, s.id, (id) => room.changeSession(project.id, "reopen", id))}>{Q.open}</button>
          <button
            data-control="quiet"
            data-tone="danger"
            data-do="ask"
            aria-label={Q.removeOf(s.name)}
            onclick={(e) => choose(e, s, (session) => ask("remove", { place: "", session }))}>{Q.removeForGood}</button
          >
        </li>
      {/each}
    </ul>
  </div>
{/if}

<style>
  .sessions-row {
    display: flex;
    align-items: stretch;
    min-width: 0;
    height: var(--f-row-height);
    margin: var(--f-row-space);
    padding: var(--f-row-pad);
    background: var(--f-row-ground);
    border-bottom: var(--f-row-line);
    border-radius: var(--f-row-corner);
    corner-shape: var(--f-curve);
    container-type: inline-size;
    user-select: none;
  }
  .fits {
    flex: 1;
    min-width: 0;
    display: flex;
  }
  .row {
    /* The tabs measure their place from here. */
    position: relative;
    flex: 0 1 auto;
    min-width: 0;
    display: flex;
    gap: var(--f-session-gap);
    overflow-x: auto;
    scrollbar-width: none;
  }
  .what,
  [role="menuitem"] {
    border: 0;
    background: none;
    color: inherit;
    cursor: pointer;
  }
  :is(.what, [role="menuitem"]):focus-visible {
    outline-offset: -2px;
  }
  .tab {
    /* Of a button that is a sign alone. */
    --side: max(24px, var(--control-height));
    /* As wide as its words. When there is no room, one that waits gives way last. */
    position: relative;
    flex: 0 1000 auto;
    min-width: calc(168px - var(--f-session-gap)); /* LEAST */
    max-width: 320px;
    display: flex;
    border-top: var(--f-session-line);
    border-right: var(--f-bar-line-of-parts);
    border-radius: var(--f-session-corner);
    corner-shape: var(--f-curve);
    background: var(--state-tab, var(--f-session-ground));
    color: var(--soft);
  }
  .tab.chosen {
    min-width: calc(172px - var(--f-session-gap)); /* FRONT */
  }
  .tab.waits {
    flex-shrink: 1;
  }
  .tab:hover {
    background: var(--state-tab, var(--f-session-over));
    color: var(--text);
  }
  .tab.chosen {
    background: var(--state-tab, var(--f-session-front));
    border-top: var(--f-session-front-line);
    box-shadow: var(--f-session-shadow);
    color: var(--text);
    /* Over the line under the row: the tab and its session are one. */
    margin-bottom: var(--f-session-drop);
  }
  /* The other one of two: on the page too, with a broken line where the first has a whole one. */
  .tab.beside {
    background: var(--state-tab, var(--f-session-shown));
    border-top: var(--f-session-shown-line);
    box-shadow: var(--f-session-shown-shadow);
    color: var(--text);
  }
  /* The place of the sessions, small, with this half full. */
  .where {
    flex: none;
    width: 15px;
    height: 11px;
    border: 1.5px solid currentColor;
    border-radius: 2px;
    background: linear-gradient(currentColor 0 0) left / 50% 100% no-repeat;
  }
  .where.right {
    background-position: right;
  }
  .what {
    flex: 1;
    min-width: 0;
    padding: var(--f-session-pad);
    /* Two lines, or one: the name and beside it how it stands. */
    display: var(--f-session-flow);
    grid-template-columns: minmax(0, 1fr);
    align-content: center;
    align-items: center;
    column-gap: 8px;
    text-align: start;
    line-height: 1.35;
  }
  .first,
  .second {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    white-space: nowrap;
  }
  /* In one line with the name, how it stands gives way first and keeps its sign: its words are in the
     line above the session too, and by the name one session is told from another. So many times more,
     that the name does not lose even a part of a point: it would end in „…“ for that. */
  .second {
    flex: 0 1000000 auto;
    min-width: calc(var(--f-session-second-space) + 20px);
  }
  /* The place of the small button, also when it is not there: a press on a tab moves none. */
  .first {
    order: var(--f-session-name-order);
    padding-right: var(--f-session-first-space);
  }
  .second {
    padding-right: var(--f-session-second-space);
    font: var(--f-state-letters);
    letter-spacing: var(--f-label-space);
    text-transform: var(--f-label-case);
    color: var(--soft);
  }
  .name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .chosen .name {
    font-weight: 600;
  }
  /* The room that it takes when it is chosen. */
  .name::after {
    content: attr(data-name);
    display: block;
    height: 0;
    overflow: hidden;
    visibility: hidden;
    font-weight: 600;
  }
  .account {
    display: var(--f-session-account);
    flex: 0 1000 auto;
    min-width: 3ch;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  /* Why one waits is what has to be read: its account gives way whole, and its space with it. It is in the line under
     the row too. */
  .tab.waits .second {
    gap: 0;
  }
  .tab.waits .account {
    /* So many times more, that the reason does not lose even a part of a point: it would end in „…“ for that. */
    flex-shrink: 1000000;
    min-width: 0;
  }
  .tab.waits .account::after {
    content: "";
    padding-inline-start: 6px;
  }
  /* The hour stands in the line under the row. */
  .second :global(time) {
    display: none;
  }
  .second :global(.mark) {
    white-space: nowrap;
  }
  .lead,
  .login {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 3px;
    font-size: 12px;
    color: var(--accent);
  }
  .login {
    flex: 0 1 auto;
    overflow: hidden;
    font-weight: 600;
    color: var(--wait);
  }
  .live {
    color: var(--good);
  }
  .more {
    position: absolute;
    /* Room for the ring of the keyboard. */
    top: var(--f-session-more);
    right: 4px;
  }
  /* Seen when the mouse or the keyboard is on the tab, and always in the same place, also when the tab
     is chosen meanwhile: the second press of two would else find it. The words under it fade, so
     no tab changes its width. */
  .shut {
    position: absolute;
    top: var(--f-session-more);
    right: calc(5px + var(--side));
    visibility: hidden;
  }
  .tab:is(:hover, :focus-within) .shut {
    visibility: visible;
  }
  .tab:is(:hover, :focus-within) :is(.first, .second) {
    --from: calc((2 * var(--side) - 4px) * var(--fades));
    mask-image: linear-gradient(to left, transparent var(--from), #000 calc(var(--from) * 1.12));
  }
  .first {
    --fades: var(--f-session-first-fade);
  }
  .second {
    --fades: var(--f-session-second-fade);
  }
  input {
    flex: 1;
    min-width: 0;
    margin: 6px 6px 6px 8px;
    padding: 1px 8px;
    border: 1px solid var(--focus);
    border-radius: var(--f-small-corner);
    background: var(--field);
    color: var(--on-field);
    font-size: 14px;
  }
  .other {
    align-self: center;
    margin: 0 6px;
    --control-ink: var(--soft);
    --control-edge: transparent;
  }
  .signs {
    flex: none;
    display: flex;
    align-items: center;
    gap: var(--control-space);
    padding: 0 6px;
    border-left: var(--f-bar-line-of-parts);
  }
  .plus {
    padding-left: 4px;
    font-size: 17px;
    color: var(--soft);
  }
  @container (max-width: 900px) {
    .word {
      display: none;
    }
  }
  .strip {
    margin: 0;
    padding: 7px 14px;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
    border-bottom: 1px solid var(--line);
    background: var(--card);
    font-size: 14px;
  }
  .strip span {
    flex: 1 1 320px;
  }
  .bad {
    color: var(--bad);
  }
  .box {
    position: fixed;
    inset: auto;
    margin: 0;
    padding: 5px;
    border: 1px solid var(--float-line);
    border-radius: var(--f-float-corner);
    corner-shape: var(--f-curve);
    background: var(--float);
    color: var(--text);
    box-shadow: var(--f-float-shadow);
    font-size: 14px;
  }
  .box[role="menu"] {
    width: 270px;
  }
  .ask {
    width: min(350px, calc(100vw - 20px));
    padding: 12px 14px;
    border-color: var(--bad);
  }
  .ask p {
    margin: 0 0 10px;
  }
  .buttons {
    display: flex;
    gap: var(--control-space);
  }
  [role="menuitem"] {
    display: block;
    width: 100%;
    padding: 4px 12px;
    border-radius: var(--f-item-corner);
    text-align: start;
  }
  [role="menuitem"]:hover {
    background: var(--hover);
  }
  [role="menuitem"]:focus {
    background: var(--chosen-focus);
    color: var(--on-chosen-focus);
    box-shadow: inset 3px 0 var(--accent);
  }
  kbd {
    float: right;
    font: inherit;
    font-size: 12px;
    color: var(--soft);
  }
  [role="menuitem"]:focus kbd {
    color: inherit;
  }
  .box small {
    display: block;
    color: var(--soft);
  }
  [role="menuitem"]:focus small {
    color: inherit;
  }
  hr {
    margin: 5px 8px;
    border: 0;
    border-top: 1px solid var(--line);
  }
  .closed {
    width: min(460px, calc(100vw - 20px));
    max-height: 60vh;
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
    gap: 8px;
    padding: 4px 6px;
  }
  .soft {
    margin-inline-end: auto;
    font-size: 13px;
    color: var(--soft);
    white-space: nowrap;
  }
</style>
