<script lang="ts">
  import { ClaudePanel, conversationAt as claudeAt } from "desk-claude-panel";
  import { CodexPanel, conversationAt as codexAt } from "desk-codex-panel";
  import { conversationAt as openCodeAt, OpenCodePanel } from "desk-opencode-panel";
  import { type OpenFile, TerminalPanel, terminalAt } from "desk-terminal-panel";
  import { SessionMark } from "desk-overview-panel";
  import { warningOf } from "./second";
  import { onMount, type Snippet, untrack } from "svelte";
  import { inForce } from "../../../panels/keys/src/force.svelte";
  import { fromHere } from "../../../panels/keys/src/late";
  import { HelpersToday, readNote, secretUses } from "../../../panels/secret-use/src";
  import Sign from "../../../theme/signs/Sign.svelte";
  import AccountCheck from "./AccountCheck.svelte";
  import EnvTried from "./EnvTried.svelte";
  import { askInTalk, loginOf, type Moment, parts, when } from "./accounts";
  import { shortOfAccount } from "./all-limits";
  import { allLimits } from "./everyLimit.svelte";
  import { accountName, hasText, openAddress, planSession, programAndAccount, type Client, type OtherModel, type Plan, type Project, type Session, type Way } from "./desk";
  import { mayWork, stateOf } from "./marks";
  import HourLine from "./messages/HourLine.svelte";
  import MessageLine from "./messages/MessageLine.svelte";
  import WorksIn from "./copies/WorksIn.svelte";
  import { K } from "./copies/words";
  import EarlyText from "./EarlyText.svelte";
  import { F } from "./firstWords";
  import { C } from "./modelChoiceWords";
  import { CLOUD, HERE } from "./modelPlaces";
  import ProcessButtons from "./ProcessButtons.svelte";
  import ProgramChoice from "./ProgramChoice.svelte";
  import Updates from "./Updates.svelte";
  import { saidOfNamed } from "./namedFile";
  import { freshWords, goesOn, hasNoKey, isOfAFile, moreOf, otherModelOf, payForStart, reason, payWords, W as Other, whoAnswers, type Held } from "./otherModels";
  import { eachPaid, howPaid, paidFrom } from "./paidWords";
  import ModelChoice from "./ModelChoice.svelte";
  import OtherModelHeld from "./OtherModelHeld.svelte";
  import { First } from "./first.svelte";
  import { notYet } from "./programs";
  import { begin as beginOnce, type Own, type Shown } from "./oneStart";
  import { room } from "./room.svelte";
  import { T as OfWindows } from "./windowsLoginWords";
  import { Q } from "./sessionWords";
  import { S } from "./startWords";
  import ToTasks from "./ToTasks.svelte";
  import { runs } from "./talks";
  import { exitCode, isLive, placeOf } from "./terminals";

  let { project, session, fold }: { project: Project; session: Session; fold: Snippet } = $props();

  let plan = $state.raw<Plan | null>(null);
  let refused = $state("");
  /** What the version of the program gives reason to say, after a first start. */
  let warning = $state("");

  const terminal = $derived(room.terminals.get(session.id));
  const talk = $derived(room.talks.get(session.id));
  const opened = $derived(talk !== undefined);
  const asTalk = $derived(session.way === "conversation");
  const live = $derived(!!terminal && isLive(terminal));
  const kept = $derived(session.conversation);
  const stage = $derived(terminal?.stage);
  const place = $derived(placeOf(session.id));
  /** What was here is being taken away: nothing of it is shown, and nothing new starts yet. */
  const parting = $derived(room.parting.has(session.id));
  /** Nothing starts without the folder of the project. */
  const gone = $derived(room.missing.has(project.id));
  /** Nothing was started here, but its text came from another computer. */
  let textOf = $state<number | null>(null);
  const came = $derived(textOf === session.id);
  $effect(() => {
    void room.round(place);
    // Each way has a text of its own.
    void asTalk;
    // While the old one goes, its text is still on the disk. It is asked when it has gone.
    if (parting) return void (textOf = null);
    if (kept !== "none" || terminal || opened) return;
    const { id } = session;
    // An answer that comes after another question was asked says nothing any more.
    let last = true;
    void hasText(id).then((has) => last && (textOf = has ? id : null), () => {});
    return () => (last = false);
  });
  /** It has a conversation or a text from before, and nothing was started since: what it showed stands
   * here, and nothing starts without a button. */
  const rests = $derived((kept !== "none" || came) && !terminal && !opened && !parting);
  /** The terminal with that text; without a text there is only the form. */
  const before = $derived(rests && !asTalk ? (void room.round(place), terminalAt(place, place)) : null);
  const label = $derived(room.profileLabel(session.profile));
  const codex = $derived(room.profiles.find((p) => p.id === session.profile)?.client === "codex");
  const client = $derived(room.profiles.find((p) => p.id === session.profile)?.client ?? "claude-code");
  /** Always a conversation, and always paid with a key. */
  const openCode = $derived(client === "opencode");
  const seen = $derived(room.seen.get(session.id));
  /** The service whose model answers here in place of Claude, paid with a key. */
  const service = $derived(room.serviceOf(session.profile));
  const warnsOf = (path: string) => (service ? saidOfNamed(path, service) : null);
  /** „Друг модел“, chosen or about to be. */
  const byOther = $derived(!!service || room.wantsOther.has(session.id));
  const fromWindows = $derived(room.isFromWindows(session.profile));
  /** Who is paid for each start, as the button says it; null for a login. */
  const payer = $derived(service?.name ?? (fromWindows ? OfWindows.payer : null));
  /** What it does now is paid so, also when the account says something else by now. */
  const byWindows = $derived(room.paidTo(session) === "windows");
  /** With the model of this session, once it is known. */
  let model = $state.raw<OtherModel | null>(null);
  $effect(() => {
    void room.profiles;
    const id = session.id;
    let last = true;
    if (!service) model = null;
    else void otherModelOf(id).then((now) => last && (model = now), () => {});
    return () => (last = false);
  });
  /** In a conversation it stands in the answers; in a terminal Claude Code says only which model it asked. */
  let toldBy = $state.raw<string | null>(null);
  /** The account and the session are new objects at each reading of them: what was told stays then. A terminal is new
   * at a start, and then it goes. */
  const asksWho = $derived(service ? session.id : null);
  $effect(() => {
    toldBy = null;
    const id = asksWho;
    if (id === null || !terminal) return;
    let last = true;
    const ask = () => void whoAnswers(id).then((now) => last && (toldBy = now), () => {});
    const hear = (e: Event) => (e as CustomEvent<number>).detail === id && ask();
    window.addEventListener("desk-answers", hear);
    ask();
    return () => {
      last = false;
      window.removeEventListener("desk-answers", hear);
    };
  });
  /** Something about the account stands in the way. */
  const trouble = $derived(!!seen && seen.say !== "go-on");
  const visit = $derived(room.visits.get(session.id));
  const checking = $derived(room.checking.has(session.id));
  /** A press that has no answer yet, also of before he went to another tab and came back. */
  const pressing = $derived(room.waiting.get(session.id));
  /** His press waits for his word on the key of an MCP server. The question is in the corner. */
  const asksKey = $derived(room.asksKey.has(session.id));
  const starting = $derived(!!pressing || asksKey);
  let accountProblem = $state("");
  /** Nothing was ever started here, so the program and the account can still be chosen. */
  const fresh = $derived(kept === "none" && !came && !terminal && !opened && !visit);
  /** He has chosen a separate copy that is not made yet: nothing starts in the project in its place. */
  let wantsCopy = $state(false);
  const offered = $derived(room.accountsFor(project, client));
  /** Accounts of this program that are on the list and are not allowed in this project. */
  const notAllowed = $derived(room.listed.filter((p) => p.client === client && !p.other && !project.allowed.includes(p.id)));
  const inARow = (all: string[]) => {
    const names = all.map((name) => Q.page.name(name));
    const end = names.pop() ?? "";
    return names.length ? Q.page.names(names.join(", "), end) : end;
  };
  /** What is left of each, as it was told last. Nothing for one that has told nothing. */
  const short = (account: string) => shortOfAccount(allLimits.all?.get(account)?.all ?? [], allLimits.now);
  $effect(() => (fresh ? allLimits.watch() : undefined));
  /** The one that a new tab takes, also when it is not the default one. */
  const last = $derived(room.lastAccount(project, client));
  // The one that a new tab has comes first. That with Claude Code is a trial until the user has
  // tried it with the real one.
  const ways = $derived<[Way, string, string][]>(
    codex
      ? [["conversation", Q.page.talk, Q.page.inTalk], ["terminal", Q.page.terminal, Q.page.itself("Codex")]]
      : openCode
      ? []
      : [["terminal", Q.page.terminal, Q.page.itself("Claude Code")], ["conversation", Q.page.talkTrial, Q.page.inTalk]],
  );

  // What would be started changes when the conversation does. A terminal that was refused
  // does not know why; the reason comes from here, and takes the place of its empty screen.
  $effect(() => {
    void kept;
    void asTalk;
    void session.profile;
    void session.copy;
    // Its account can go off the list and come back, and so can the tick for this project.
    void room.profiles;
    void mayNot;
    void gone;
    if (off || (!opened && (!terminal || stage === "failed"))) void look();
  });

  // "Пусни отново" was not let: the reason takes the place of the empty screen.
  $effect(() => {
    if (trouble && stage === "failed") room.endTerminal(session.id);
  });

  // The start gave the conversation a number, or told that there is one.
  $effect(() => {
    if (stage && stage !== "starting") untrack(() => room.refresh(project.id));
  });

  // It was pressed here, and the user was elsewhere when the answer came.
  $effect(() => {
    if (room.pressedTalks.has(session.id)) untrack(() => room.takePressedTalk(session.id));
  });

  // „Започни деня“ presses „Продължи“ here. Only for a conversation that goes on: one that would begin anew is left
  // to him.
  $effect(() => {
    const asked = room.goesOn;
    if (asked?.session !== session.id || starting || checking || parting || visit || (terminal && !terminal.canStart)) return;
    const whyNot = () => accountProblem || refused || (held && payer && held.why !== "not-pressed" ? reason(held, payer, label).what : "");
    const not = () =>
      untrack(() => {
        room.goesOn = null;
        asked.tell({ go: false, why: whyNot() });
      });
    if (refused || kept !== "known" || off) return not();
    // It was open here already, and its program has ended.
    if (opened) {
      if (!above.stage || above.canEnd || above.stage === "starting") return;
      if (!(returns ? returns.canGoOn : above.canStart)) return not();
    } else if (!terminal) {
      if (!plan || (asTalk && !above.rests)) return;
      if (asTalk && above.rests !== "returns") return not();
    }
    untrack(() => {
      room.goesOn = null;
      const goes = opened ? goOnHere(asked.wanted) : begin("button", false, { ...shown, onlyReturns: true });
      void goes.then((go) => {
        // He went to the session, or left it, in the middle: the view that is there now presses.
        if (!go && away && asked.wanted()) room.goesOn = asked;
        else asked.tell({ go, why: go || away ? "" : whyNot() });
      });
    });
  });

  /** „Продължи“ in the panel of one that has ended here. */
  async function goOnHere(wanted: () => boolean): Promise<boolean> {
    const [one, panel] = [returns, above];
    if (!(await (payer ? begin("panel") : hearFree())) || away || !wanted()) return false;
    if (one) one.goOn();
    else panel.start();
    return true;
  }

  // The panel of OpenCode starts nothing when it comes on the page. What opened it here was a press that has been
  // heard and paid for already, so that press goes on in the panel, once.
  let pressedOn = false;
  $effect(() => {
    const [one, rests] = [ofOpenCode, ofOpenCode?.rests];
    if (!opened) pressedOn = false;
    else if (one && rests && !pressedOn) {
      pressedOn = true;
      untrack(() => (rests === "returns" ? one.goOn() : one.start()));
    }
  });

  // „Продължи“ and „Нов разговор“ of a conversation are in the panel itself. From then on it is
  // one of those that are open here.
  let rested = false;
  $effect(() => {
    if (above.rests) rested = true;
    else if (rested && above.stage && !ofClaude?.handed) {
      rested = false;
      if (untrack(() => rests)) room.startTalk(session.id);
    }
  });

  // Before anything else asks: what is asked of the first tab is not asked of the next one.
  let keyboard = untrack(() => room.takeKeyboard(placeOf(session.id)));
  /** The button that starts comes when the program has said what would be started. */
  const mayStill = fromHere();
  /** Never from the session beside this one; and once the user has been here, as in any other. */
  const mayTake = () => keyboard !== false && room.tabOf(project) === place;
  /** What is drawn from now on comes after a press in this view, and not with its tab. */
  let stands = false;
  onMount(() => {
    if (mayTake()) terminal?.focus();
    stands = true;
  });

  /** A refusal may be of a moment: it is asked again, else „Пусни“ comes only after he has left the
   * session and come back. */
  const LOOK_AGAIN = 5000;
  let again: ReturnType<typeof setTimeout> | undefined;
  let looking = $state.raw<First<Plan> | null>(null);
  /** This view is gone from the page, and with it its session. A start that was pressed here still waits
   * for its answer: `left` is what was asked for it last. */
  let away = false;
  let left: First<Plan> | null = null;
  onMount(() => () => (([away, left, looking] = [true, looking, null]), clearTimeout(again)));
  /** `more`: nothing has changed, but no answer has come; the first that comes counts. */
  async function look(more = false): Promise<Plan | null> {
    clearTimeout(again);
    // An effect calls this too, and must not go round because of what is written here.
    let mine = untrack(() => looking);
    if (more && mine && !mine.over) mine.again();
    // The account can be changed again before the answer for the earlier one comes.
    else looking = mine = hearPlan(new First(() => planSession(session.id)));
    return mine.answer.then((plan) => (mine === looking || mine === left ? plan : null), () => null);
  }

  function hearPlan(mine: First<Plan>) {
    void mine.answer
      .then((plan) => [plan, ""] as const, (e) => [null, String(e)] as const)
      .then(([now, why]) => {
        if (mine !== looking) return;
        [plan, refused] = [now, why];
        // That the folder has gone is said once, and goes when it is back.
        if (gone && why === accountProblem) accountProblem = "";
        if (why && stage === "failed") room.endTerminal(session.id);
        // It may be the folder, that went while the window is open.
        if (why && !gone) void room.lookForFolders();
        if (why) again = setTimeout(() => !terminal && !opened && void look(), LOOK_AGAIN);
      });
    return mine;
  }

  async function change(what: Promise<string>) {
    accountProblem = await what;
  }
  const changeClient = (kind: Client) => change(room.changeClient(project, session, kind));
  /** To the other program that can work with the chosen model: Claude Code can with Ollama in the cloud. */
  const switches = $derived.by(() => {
    const place = service && fresh ? room.placeOfAccount(session.profile) : null;
    const wanted = model && !isOfAFile(model.model) ? model.model : null;
    if (!place || !wanted || place.id !== CLOUD) return null;
    return () => room.chooseModel(session, place.id, wanted, openCode ? "claude-code" : "opencode");
  });
  const changeAccount = (profile: string) => change(room.changeAccount(project, session, profile, session.way));

  async function press(e: SubmitEvent) {
    e.preventDefault();
    if (starting || (trouble && !payer) || checking || parting) return;
    // What stood on the button when it was pressed.
    await begin("form", held?.why === "new-version");
  }
  /** The model that stood beside the button, by session: the press was for that one. */
  const stood = new Map<number, OtherModel | null>();
  /** Only a file of a project says which model it is: he chooses first. */
  const ofAFile = $derived(!!model && isOfAFile(model.model));

  const shown: Shown = {
    get project() { return project.id; },
    get id() { return session.id; },
    get client() { return client; },
    get goesOn() { return kept !== "none"; },
    get asTalk() { return asTalk; },
    get payer() { return payer; },
    get inPanel() { return asTalk && rests && !!above.rests; },
    get above() { return above; },
  };
  const own: Own = {
    planned: async (id, more) => !!(await (away ? planSession(id).catch(() => null) : look(more))),
    pay: (id, fine) => payForStart(id, fine, stood.get(id) ?? null),
    isOnPage: () => !away,
  };

  async function begin(from: "form" | "button" | "panel", fine = false, one = shown): Promise<boolean> {
    if (room.waiting.has(one.id) || (wantsCopy && one.id === session.id)) return false;
    if (!away) accountProblem = "";
    // As it stands at the press: he can answer from another page.
    const pressed = { ...one };
    if (!away) stood.set(one.id, model && { ...model });
    const found = await hearKeys(pressed.id, from === "panel", () => beginOnce(pressed, from, fine, room, own));
    if (found === false) return false;
    if (!found?.go) room.forgetKeys(pressed.id);
    // On another page by now: there is nobody here to be told.
    if (!found || away) return !!found?.go;
    if (found.warning !== undefined) warning = found.warning;
    accountProblem = found.problem ?? "";
    // What the check says is wrong stays until the next press. But it may be the folder, that went before
    // the window knew it: then `look` says it.
    if (found.problem && found.folder && !terminal) await (gone ? look() : room.lookForFolders());
    return found.go;
  }

  /** His word on the keys of the MCP servers, for which later the program would not wait. */
  let inPanel = false;
  async function hearKeys<T>(id: number, panel: boolean, start: () => T | Promise<T>): Promise<T | false> {
    inPanel = panel;
    const found = await room.askKeys(id, () => {
      inPanel = false;
      if (!(panel && away)) return start();
      room.forgetKeys(id);
      return false as const;
    });
    inPanel = false;
    return found;
  }
  // Nothing starts in a panel that is not on the page, so its question goes with it.
  onMount(() => {
    const { id } = session;
    return () => inPanel && room.forgetKeys(id, true);
  });

  /** For the buttons of the panel itself, that start the program in the conversation. */
  async function hearPress() {
    if (starting || checking || parting) return false;
    // What stood on the button when it was pressed.
    return begin("panel", held?.why === "new-version");
  }
  /** The same where nothing is paid: there only the keys are asked about. */
  const startFree = async (start: () => unknown) => !(starting || checking || parting) && hearKeys(session.id, true, start);
  const hearFree = async () => (await startFree(() => true)) === true;

  /** The button in the line above, of a program that has ended. */
  async function pay() {
    if (!opened) return void (starting || checking || parting || (await begin("button", held?.why === "new-version")));
    const [one, panel] = [returns, above];
    if (!(await hearPress())) return;
    if (one?.canGoOn) one.goOn();
    else panel.start();
  }

  /** The user has looked at the official screen. A "yes" goes on with what it stopped. */
  async function sayAccount(yes: boolean) {
    const pressed = { ...shown };
    const { id } = pressed;
    const problem = await room.answerAccount(id, yes);
    if (!away) accountProblem = problem;
    if (problem || !yes) return;
    if (room.visits.has(id)) await room.endVisit(id);
    if (room.seen.get(id)?.say !== "go-on") return;
    if (room.talks.has(id)) await (pressed.client === "codex" && askInTalk(placeOf(id)));
    else if (!room.terminals.has(id)) await begin("button", false, away ? pressed : shown);
  }

  async function checkAgain() {
    accountProblem = "";
    if (opened && codex) await askInTalk(placeOf(session.id)).catch((e) => (accountProblem = String(e)));
    else {
      accountProblem = await room.check(session.id, terminal || opened ? "middle" : "look");
      if (accountProblem && !away && !terminal) await (gone ? look() : room.lookForFolders());
    }
  }

  /** What the panel would say and do in a head of its own. What the buttons ask or open is drawn by
   * the panel. */
  const ofCodex = $derived(codex ? codexAt(place) : null);
  const ofOpenCode = $derived(openCode ? openCodeAt(place) : null);
  const ofClaude = $derived(codex || openCode ? null : claudeAt(place));
  /** One that can go on with the conversation after its program has ended. */
  const returns = $derived(ofOpenCode ?? ofClaude);
  const answers = $derived(terminal ? toldBy : (ofClaude?.answers ?? null));
  const above = $derived(ofCodex ?? ofOpenCode ?? claudeAt(place));
  /** Its account is off the list, or not allowed in this project. */
  const mayNot = $derived(!project.allowed.includes(session.profile) || room.profiles.some((p) => p.id === session.profile && p.offSince !== null));
  /** Its program works now, in which way. */
  const working = $derived(live ? "terminal" : opened && above.canEnd ? "conversation" : null);
  /** What the page knows by itself of an account that is paid with a key: it is off the list, or the tick
   * was taken away. While its program works nobody asks about the account, and later nothing can start. */
  const shut = $derived.by<Held | null>(() => {
    if (!service || !mayNot) return null;
    const own = room.profiles.find((p) => p.id === session.profile);
    return own && own.offSince !== null ? { why: "off-the-list", noKey: hasNoKey(own.other) } : { why: "not-allowed-here" };
  });
  const taken = $derived(!!shut && !!working);
  const held = $derived<Held | null>(shut ?? (payer ? (seen?.held ?? null) : null));
  /** For the buttons of the panel itself. */
  const paid = $derived(
    payer
      ? { words: { begin: payWords(payer, held, false, !!service), goOn: payWords(payer, held, true, !!service), fresh: freshWords(payer, !!service) }, busy: starting || checking || parting, first: hearPress }
      : { busy: starting || checking || parting, first: hearFree },
  );
  /** A conversation that has ended or is from before and still stands here, of such an account. Its
   * panel could only say that it does not start, and not why. */
  const off = $derived((opened ? !above.canEnd : rests && asTalk) && mayNot);
  const toTerminal = $derived(
    came && kept === "none"
      ? Q.page.newInTerminal
      : ofClaude?.byItself
        ? `${Q.sameInTerminal} ${Q.page.itselfThere}`
        : Q.sameInTerminal,
  );
  /** What starts from this page keeps „Claude сам“ of the conversation before it: see `terminals.rs`. */
  const byItself = $derived(!codex && plan?.arguments.some((one, at, all) => one === "auto" && all[at - 1] === "--permission-mode"));
  const changeWay = () => room.changeWay(project.id, session.id, asTalk ? "terminal" : "conversation");
  /** The panel is on the page, with what is open or with what is from before. */
  const talks = $derived(!visit && !terminal && (opened || (rests && asTalk && (!refused || off))));

  /** The editor shows the project: a file of a copy is not opened as the one of the same name there. */
  const openFile = (file: OpenFile) => {
    if (session.copy) room.problem = K.notOpened;
    else room.openFile(project.id, file);
  };

  const quoted = (words: string[]) => words.map((w) => (/\s/.test(w) ? `"${w}"` : w)).join(" ");
  /** The line comes a second or more after the press on „Пусни“. Who writes in a file by then goes on
   * in the file: else the rest would be sent to the program as messages. */
  const type = (talk: HTMLElement) => {
    if (!mayTake()) return;
    const now = document.activeElement;
    const elsewhere = stands && now && now !== document.body && !talk.closest("article")?.contains(now);
    if (!elsewhere) talk.querySelector("textarea")?.focus();
  };
  /** Only after a press on a sign or a tab, so that Enter starts; not when a project comes to the front. */
  const first = (button: HTMLElement) => {
    // A button that cannot be pressed yet cannot have the keyboard: it gets it when it can.
    if (parting) return;
    if (keyboard && mayStill(button.closest("article"))) button.focus();
  };
  /** An Enter that is still down from the press before starts nothing. */
  const once = (e: KeyboardEvent) => e.key === "Enter" && e.repeat && e.preventDefault();

  const endsToo = () => warningOf(place);
  /** It comes under a form that can be longer than the window, after his press. */
  const inSight = (node: HTMLElement) => node.scrollIntoView({ block: "nearest" });
</script>

{#snippet sign(name: "close" | "menu" | "copy", size?: number)}<Sign {name} {size} />{/snippet}

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<article aria-label={session.name} data-of={session.id} onfocusin={() => (keyboard = keyboard === false ? null : keyboard)}>
  <div class={["line", { many: opened && !terminal && !visit }]} data-how={visit ? undefined : stateOf(session.id)}>
    {#if visit}
      <span class="about login" data-what="unchecked">
        <Sign name="login" size={13} />
        {programAndAccount(session, label)} · {Q.page.loginOpen}
      </span>
    {:else}
      <SessionMark session={session.id} more />
      <span class="about">
        <span class="more">{`${session.program} · `}</span>{accountName(label)}{exitCode(terminal)}
        {#if opened && above.model}<span class="own more" data-what="model">· {above.model}</span>{/if}
        {#if codex && !opened}<span class="own more">· {Q.page.approvals}</span>{/if}
        {#if asTalk && !codex}<span class="own" data-what="trial">· {Q.page.trial}</span>{/if}
      </span>
      <!-- With a login of Windows nobody was asked who is logged in, and that answer can outlive the tick. -->
      {#if seen && !trouble && !payer && seen.code !== "other-model"}
        <details class="checked" data-what="checked">
          <summary>{Q.page.checked(when(seen.at))}</summary>
          <div>
            {#if seen.now}
              {#each parts(seen.now) as [name, value] (name)}<span>{name}: {value}</span>{/each}
            {/if}
            {#if seen.answered}<span>{Q.page.confirmedHere}</span>{/if}
          </div>
        </details>
      {/if}
      <HelpersToday session={place} open={() => room.toHelpers(project.id)} />
      {#if terminal}
        <ProcessButtons
          {terminal}
          works={mayWork(session.id)}
          fresh={kept === "none" ? undefined : () => (room.wantsFresh = session.id)}
          shut={!!shut && !working}
          first={payer ? undefined : { disabled: starting, start: () => startFree(() => terminal.start()) }}
          paid={payer ? { words: payWords(payer, held, kept !== "none", !!service), disabled: starting || checking || parting, start: pay } : undefined}
        />
      {:else if talks && ofCodex && !off}
        <button
          data-control="quiet"
          data-do="past"
          aria-label={Q.page.earlier}
          aria-haspopup="dialog"
          aria-expanded={ofCodex.pastOpen}
          title={inForce.keys.title("codex.earlier", Q.page.earlierHint)}
          onclick={() => (ofCodex.pastOpen = !ofCodex.pastOpen)}
        ><span>{Q.page.earlierShort}<span class="more">{Q.page.earlierMore}</span></span></button>
      {/if}
      {#if opened && !terminal}
        {#if ofCodex?.account?.warns}
          <span class="login" data-what="codex-account"><Sign name="login" size={13} /> {ofCodex.account.words}</span>
        {/if}
        <button data-control="quiet" data-do="details" aria-expanded={above.details} onclick={() => (above.details = !above.details)}>{Q.page.details}</button>
        {#if above.canEnd}
          <button data-control="quiet" data-do="end" title={Q.page.endHint(session.program)} onclick={() => above.askToEnd()}>{Q.page.end}</button>
        {:else if off}
          <!-- Nothing here starts it: why is said below. -->
        {:else if payer && (returns?.canGoOn || above.canStart)}
          <button data-control="main" data-do="start" title={Q.page.nothingSent} disabled={starting || checking || parting} onclick={pay}>{payWords(payer, held, !!returns?.canGoOn, !!service)}</button>
        {:else if returns?.canGoOn}
          <button data-control="main" data-do="start" title={Q.page.goOnHint(session.program)} disabled={starting} onclick={() => startFree(() => returns.goOn())}>{Q.page.goOn}</button>
        {:else if above.canStart}
          <button data-control="main" data-do="start" disabled={starting} onclick={() => startFree(() => above.start())}>{Q.page.again}</button>
        {/if}
        {#if ofClaude}
          <button data-control="quiet" data-do="way" aria-label={Q.toTerminal} title={toTerminal} onclick={changeWay}>{Q.page.terminal}</button>
        {/if}
      {/if}
    {/if}
    {@render fold()}
  </div>
  {#if seen?.code === "same-new-plan" && !visit}
    <p class="news" data-what="new-plan">{Q.page.newPlan(seen.now?.plan ?? null)}</p>
  {/if}
  {const otherVersion = $derived(room.otherCodex.get(session.id))}
  {#if otherVersion && !asTalk && codex}
    <p class="news" data-what="other-codex">
      <span>{F.otherCodex(otherVersion)}</span>
      <button data-control="sign" data-do="other-codex-read" aria-label={F.read} title={F.read} onclick={() => room.otherCodexRead(session.id)}><Sign name="close" /></button>
    </p>
  {/if}
  {#if warning}
    <p class="news" data-what="version">
      <span>{warning}</span>
      <button data-control="sign" data-do="version-read" aria-label={Q.ok} title={Q.ok} onclick={() => ((warning = ""), terminal?.focus())}><Sign name="close" /></button>
    </p>
  {/if}

  {#if service && !codex && !openCode}<EnvTried asks={() => room.lookFor("claude-code")} />{/if}

  <MessageLine {session} />
  <HourLine {project} {session} />

  <!-- No answer for a long time. Whichever comes first counts, and the session starts once: see first.svelte.ts. -->
  {#snippet late()}
    {const waits = $derived(pressing?.late ? pressing : looking?.late && !terminal && !opened ? looking : null)}
    {#if waits}
      <div class="late" role="status" data-what="late">
        <p>{waits === pressing ? S.late : S.lateLook}</p>
        <button type="button" data-control="quiet" data-do="try-again" onclick={() => waits.again()}>{S.again}</button>
      </div>
    {/if}
  {/snippet}

  {#snippet other()}
    {#if !openCode}
      <button type="button" data-control="quiet" data-do="way" onclick={changeWay}>
        {asTalk ? Q.toTerminal : codex ? Q.toTalk : Q.toTalkTrial}
      </button>
    {/if}
    {#if !asTalk && kept === "in-the-program"}
      <span class="soft">{Q.page.talkFromBeginning(session.program)}</span>
    {:else if asTalk && ofClaude}
      <span class="soft">{toTerminal}</span>
    {/if}
  {/snippet}

  <!-- What became of the key of a server: he may be on another page when the question comes. -->
  {#snippet key()}
    {const question = $derived(secretUses.now.questions.find((q) => q.session === place && q.server))}
    {const note = $derived(secretUses.now.notes.find((n) => n.session === place && n.server && !n.read))}
    {#if asksKey && question}
      <div class="late" role="status" data-what="asks-key" {@attach inSight}>
        <p>{Q.page.asksKey(question.server ?? "")}</p>
        <button type="button" data-control="quiet" data-do="no-start" onclick={() => room.forgetKeys(session.id)}>{Q.page.noStart}</button>
      </div>
    {:else if question}
      <div class="late" role="status" data-what="waits-key"><p>{Q.page.waitsKey(question.server ?? "")}</p></div>
    {:else if note}
      <div class="late" role="status" data-what="no-key">
        <p>{note.words}</p>
        <button type="button" data-control="quiet" data-do="no-key-read" onclick={() => void readNote(place).catch(() => {})}>{Q.ok}</button>
      </div>
    {/if}
  {/snippet}

  <!-- His MCP servers: they are programs, so he reads it before he presses. -->
  {#snippet servers()}
    {#if plan?.servers.length}<p class="note" data-what="servers">{Q.page.servers(inARow(plan.servers), plan.servers.length > 1)}</p>{/if}
    {#if plan?.serversStay.length}
      <p class="note" data-what="servers-stay">
        {Q.page.serversStay(inARow(plan.serversStay), plan.serversStay.length > 1)}
        <button type="button" data-control="quiet" data-do="to-servers" onclick={() => room.toServers()}>{Q.page.toServers}</button>
      </p>
    {/if}
    {#if plan?.serversOnlyInTalk.length}<p class="note" data-what="servers-only-in-talk">{Q.page.serversOnlyInTalk(inARow(plan.serversOnlyInTalk), plan.serversOnlyInTalk.length > 1)}</p>{/if}
    {#if plan?.serversInProject?.length}<p class="note" data-what="servers-in-project">{K.serversInProject(inARow(plan.serversInProject))}</p>{/if}
    {#if plan?.serversOfFiles.length}
      {const more = $derived(plan.serversOfFilesMore)}
      <p class="note" data-what="servers-of-files">{Q.page.serversOfFiles([...plan.serversOfFiles.map((name) => Q.page.name(name)), ...(more ? [Q.page.oneMore(String(more))] : [])].join(", "))}</p>
    {/if}
    {#if plan?.serversUnread}<p class="note" data-what="servers-unread">{Q.page.serversUnread}</p>{/if}
  {/snippet}

  {#snippet details()}
    {#if plan}
      <details>
        <summary>{Q.page.whatStarts}</summary>
        <dl>
          <dt>{Q.page.program}</dt>
          <dd>{plan.program}</dd>
          <dt>{Q.page.arguments}</dt>
          <dd data-what="arguments">{quoted(plan.arguments)}</dd>
          <dt>{Q.page.folder}</dt>
          <dd>{plan.folder}</dd>
          <dt>{Q.page.account}</dt>
          <dd>{plan.account}</dd>
          <dt>{Q.page.setHere}</dt>
          <dd data-what="own">{plan.ownVariables.join(", ")}</dd>
          <dt>{Q.page.otherVariables}</dt>
          <dd>{plan.otherVariables.join(", ")}</dd>
        </dl>
        <p class="soft">
          {Q.page.onlyNames}
          {#if !asTalk || !codex}{Q.page.noUpdate(session.program)}{/if}
        </p>
      </details>
    {/if}
  {/snippet}

  {#snippet through()}
    {#if switches}<button type="button" data-control="quiet" data-do="other-program" disabled={starting || checking || parting} onclick={() => void change(switches())}>{C.through}: {openCode ? "Claude Code" : "OpenCode"}</button>{/if}
  {/snippet}

  {#snippet pays()}
    <!-- One from a file has no account of his yet: whom he will pay is not known. -->
    {#if service && !ofAFile}
      <p class="pays" data-what="pays">
        {#if answers}
          <b data-what="answers" title={terminal ? Other.byProgram : Other.byAnswer}>{(terminal ? Other.asks : Other.answers)(answers, service.name)}</b>
          {#if model && model.model !== answers}<span data-what="chosen">{Other.chosen(model.model)}</span>{/if}
        {:else}
          <b>{service.name}</b>
          {#if model}<span>{model.model}</span>{/if}
        {/if}
        {const at = $derived(room.placeOfAccount(session.profile))}
        {const spends = $derived(service.moneyPage)}
        {#if service.place === HERE}
          <span data-what="to-whom" data-host="">{paidFrom(service)}</span>
        {:else}
          {#if howPaid(service) === "account"}<strong>{Q.page.paid}</strong>{:else}<span>{paidFrom(service)}</span>{/if}
          <span data-what="to-whom" data-host={at?.hosts[0] ?? ""}>{Q.page.goesTo(at?.hosts[0] ?? service.name)}</span>
        {/if}
        {#if spends}<button type="button" data-control="quiet" data-do="money" title={spends} onclick={() => openAddress(spends)}>{Q.page.spending}</button>{/if}
      </p>
    {:else if byWindows}
      <p class="pays" data-what="pays">
        <b>{OfWindows.name}</b> <strong>{OfWindows.pays}</strong> <span>{OfWindows.paysHow}</span>
        {#if room.paysOn(session) && !asTalk}<span data-what="pays-on">{OfWindows.goesOn}</span>{/if}
      </p>
    {/if}
  {/snippet}

  {#snippet account(works: boolean)}
    {#if payer && held}
      <div class="account">
        <OtherModelHeld
          {held}
          service={payer}
          account={label}
          project={project.id}
          profile={session.profile}
          runs={working ?? (terminal ? "ended" : null)}
        />
      </div>
    {:else if seen && trouble}
      <div class="account">
        <AccountCheck
          {seen}
          {client}
          {label}
          runs={works}
          busy={checking}
          waits={parting}
          visiting={!!visit}
          own={room.isOwnLogin(session.id)}
          answer={sayAccount}
          again={checkAgain}
          visit={() => room.visit(session.id)}
          page={() => room.toAccounts(session.profile)}
        />
      </div>
    {/if}
    {#if accountProblem}<p class="account bad" role="alert">{accountProblem}</p>{/if}
  {/snippet}

  {#if visit}
    <div class="step" data-what="visit" data-why={visit.why}>
      <div class="says">
        {#if visit.why === "login"}
          <p><b>{Q.page.loginTitle(accountName(label), session.program)}</b></p>
          <p>{Q.page.loginOnly}</p>
          <p>{Q.page.loginThen}</p>
        {:else}
          <p><b>{Q.page.lookTitle(session.program)}</b></p>
          <p>{Q.page.lookOnly}</p>
          <p>{Q.page.lookThen}</p>
        {/if}
      </div>
      <div class="starts">
        <button data-control="quiet" data-do="visit-close" onclick={() => room.endVisit(session.id)}>
          {visit.why === "login" ? Q.page.cancelLogin : Q.page.closeProgram(session.program)}
        </button>
        {#if visit.why === "look"}
          <button data-control="quiet" data-do="visit-again" disabled={checking} onclick={() => room.check(session.id, "look")}>{Q.page.checkAgain}</button>
        {/if}
        <details class="long">
          <summary>{Q.page.more}</summary>
          <p>
            {Q.page.youLogIn(session.program)}
            {visit.why === "login" ? Q.page.loginHelp(session.program) : Q.page.lookHelp}
          </p>
        </details>
        {#if seen && !trouble}<span data-what="visit-good">{Q.page.isIn(session.program)}</span>{/if}
      </div>
    </div>
    {#if seen && seen.at > visit.since}{@render account(false)}{/if}
    <div class="terminal visiting"><TerminalPanel program={loginOf(session.id)} place={loginOf(session.id)} head={false} {sign} {openAddress} /></div>
  {:else if terminal}
    {@render account(live)}
    {@render pays()}
    {@render key()}
    {@render late()}
    <div class="terminal"><TerminalPanel program={place} {place} head={false} pictures {endsToo} {sign} {openAddress} {openFile} /></div>
    {#if !session.copy}<ToTasks {project} {session} />{/if}
  {:else if talks}
    {@render account(live)}
    {@render pays()}
    {@render key()}
    {@render late()}
    {#if off && refused && !shut}<p class="account bad" role="alert" data-what="off-the-list">{refused}</p>{/if}
    {#if !opened}
      {@render servers()}
      <div class="rests">{@render other()}{@render details()}</div>
    {/if}
    {#key room.round(place)}
      <div class="talk" {@attach type}>
        {#if codex}
          <CodexPanel
            program={place}
            {place}
            {endsToo}
            account={accountName(label)}
            head={false}
            waits={!opened}
            reads={off}
            openFile={({ path, line }) => {
              if (session.copy) room.problem = K.notOpened;
              else void room.files.get(project.id)?.files.docs.open(path, { number: line, column: 0, length: 0 });
            }}
            {sign}
            inTerminal={changeWay}
          />
        {:else if openCode}
          <OpenCodePanel program={place} {place} head={false} reads={off} {paid} stopped={taken ? goesOn.line : undefined} toOwn={() => room.toModels()} {sign} {warnsOf}>
            {#snippet first()}
              <p data-what="trial-says">{Q.page.trialOpen} {service ? eachPaid(service) : ""}</p>
            {/snippet}
          </OpenCodePanel>
        {:else}
          <ClaudePanel program={place} {place} {endsToo} head={false} waits={!opened} reads={off} {paid} stopped={taken ? goesOn.line : undefined} {sign} {warnsOf}>
            {#snippet first()}
              <p data-what="trial-says">
                {service ? Q.page.trialPaid(service.name) : byWindows ? OfWindows.trial : Q.page.trialSays}
              </p>
            {/snippet}
            {#snippet login()}
              <p>{service ? Q.page.keyRefused(service.name) : byWindows ? OfWindows.refused : Q.page.loginRefused}</p>
            {/snippet}
          </ClaudePanel>
        {/if}
      </div>
    {/key}
    {#if opened && !session.copy}<ToTasks {project} {session} />{/if}
  {:else}
    <form class={["before-start", { above: before?.earlier }]} onsubmit={press} onkeydowncapture={once}>
      {#if fresh}
        <ProgramChoice now={byOther ? "opencode" : client} disabled={starting || checking || parting} change={changeClient} />
      {/if}
      {#if byOther && (fresh || ofAFile)}
        <ModelChoice {project} {session} {model} {client} disabled={starting || checking || parting} />
      {/if}
      {#if fresh && !byOther}
        <Updates {client} asks={codex ? () => room.lookFor("codex") : undefined} />
        <fieldset disabled={starting || checking || parting}>
          <legend>{Q.page.account}</legend>
          {#each offered as p (p.id)}
            <label class={{ chosen: p.id === session.profile }}>
              <input
                type="radio"
                name="account"
                value={p.id}
                checked={p.id === session.profile}
                onchange={(e) => {
                  notYet(e, session.profile);
                  void changeAccount(p.id);
                }}
              />
              {accountName(p.label)}
              {#if p.fromWindows}<span class="soft">{OfWindows.pays}</span>
              {:else if p.id === project.profile}<span class="soft">{Q.page.byDefault}</span>
              {:else if p.id === last}<span class="soft">{Q.page.usedLast}</span>{/if}
              {#if !p.fromWindows && short(p.id)}<span class="soft" data-limits-of={p.id}>{short(p.id)}</span>{/if}
            </label>
          {/each}
          <button type="button" data-control="quiet" data-do="new-account" onclick={() => room.toNewAccount(project, session)}><span aria-hidden="true">+</span> {Q.page.addAccount}</button>
        </fieldset>
        {#if notAllowed.length}
          <p class="soft" data-what="not-allowed">
            {Q.page.notAllowed(inARow(notAllowed.map((p) => accountName(p.label))), notAllowed.length > 1)}
            <button type="button" data-control="quiet" data-do="to-settings" onclick={() => room.toSettings(project.id)}>{Q.page.settings}</button>
          </p>
        {/if}
      {/if}
      {#if fresh && ways.length && (!byOther || service)}
        <fieldset disabled={starting || checking || parting}>
          <legend>{Q.page.how}</legend>
          {#each ways as [value, name, about] (value)}
            <label class={{ chosen: value === session.way }}>
              <input
                type="radio"
                name="way"
                {value}
                checked={value === session.way}
                onchange={(e) => {
                  notYet(e, session.way);
                  void room.changeWay(project.id, session.id, value);
                }}
              />
              <span><strong>{name}</strong> <span class="soft">{about}</span></span>
            </label>
          {/each}
        </fieldset>
      {/if}
      {#if fresh}
        <WorksIn project={project.id} {session} disabled={starting || checking || parting} bind:waits={wantsCopy} came={(sessions) => room.gotCopy(project.id, sessions)} toPage={() => room.toCopies(project.id)} />
      {/if}
      {#if (byOther && !service) || ofAFile || wantsCopy}
        <!-- No model is chosen: there is nothing to start. -->
      {:else if refused && shut}
        {@render account(false)}
      {:else if refused}
        <p class="bad" role="alert">{refused}</p>
        <!-- Such as when OpenCode is not on this computer: the same model can work through the other program. -->
        {#if switches && !gone}<div>{@render through()}</div>{/if}
      {:else if plan && trouble && !payer}
        {@render account(false)}
      {:else if plan}
        {#if service && model}
          {#if !fresh}{@render pays()}{/if}
          {@render account(false)}
        {:else if payer}
          {@render account(false)}
        {:else if !room.startedAccounts.has(session.profile) && !seen}
          <p class="note" data-what="login">
            {Q.page.neverStarted(label, session.program)}
          </p>
        {/if}
        {#if asTalk && !service}
          <p class="note" data-what="asks">
            {codex ? Q.page.codexAsks : byItself ? Q.page.itselfHere : Q.page.asksYou}
          </p>
        {/if}
        {#if byItself && !asTalk}
          <p class="note" data-what="by-itself">
            {Q.page.itselfInTerminal(kept !== "none")}
          </p>
        {/if}
        {#if kept === "in-the-program"}
          <p class="note">{Q.page.choosesThere(session.program)}</p>
        {/if}
        {@render servers()}
        <div class="starts">
          <button type="submit" data-control="main" data-do="start" disabled={checking || starting || parting || (!!service && !model)} {@attach first}>
            {payer ? payWords(payer, held, kept !== "none", !!service) : kept === "none" ? Q.page.start : Q.page.goOn}
          </button>
          {#if checking}<span class="soft" role="status">{service ? Q.page.checksKey : fromWindows ? OfWindows.checks : Q.page.checksAccount}</span>
          {:else if pressing}<span class="soft" role="status">{Q.page.checksProgram}</span>{/if}
          {#if before && kept !== "none"}
            <button type="button" data-control="quiet" data-do="fresh-ask" onclick={() => (room.wantsFresh = session.id)}>{Q.fresh}</button>
          {/if}
          {#if !fresh}{@render other()}{/if}
          <!-- Such as after „В терминал“. Where there is a text, it says so itself. -->
          {#if before && !before.earlier && kept === "known"}
            <span class="soft" data-what="same-talk">{Q.page.sameThere(session.program)}</span>
          {/if}
        </div>
        {#if accountProblem && !service}<p class="bad" role="alert">{accountProblem}</p>{/if}
        {#if service}
          <details data-what="more">
            <summary>{C.more}</summary>
            <p class="soft" data-what="works-through">{C.through}: {session.program}. {C.throughSays}</p>
            <dl>{#each moreOf(service) as [name, text] (name)}<dt>{name}</dt><dd>{text}</dd>{/each}</dl>
            {@render through()}
          </details>
        {/if}
        {@render details()}
      {/if}
      {@render key()}
    {@render late()}
      {#if accountProblem && !(plan && !refused)}<p class="bad" role="alert">{accountProblem}</p>{/if}
    </form>
    {#if before}
      <!-- It has its room also while it is not known whether there is a text. -->
      {#key room.round(place)}
        <div class={["earlier", { none: !before.earlier }]} data-what="earlier">
          <TerminalPanel program={place} {place} head={false} waits earlier="away" {sign} {openAddress} {openFile} />
        </div>
      {/key}
    {/if}
  {/if}
  {#if !visit}<EarlyText {place} program={session.program} {terminal} starts={!asTalk && starting} />{/if}
</article>

<style>
  article {
    container: session / inline-size;
    /* For the text that waits for the program: EarlyText.svelte. */
    position: relative;
    flex: 1 1 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .starts {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px var(--control-space);
  }
  /* The words of the check give way first. The state and the name of the account are what the line is
   * for: they stay whole. */
  .line :global(details),
  .line :global(.mark) {
    flex: none;
    min-width: 0;
    white-space: nowrap;
  }
  .line .about.about.about {
    flex: 1 1 auto;
  }
  .line details.checked {
    flex: 0 100000 auto;
    min-width: 1em;
  }
  /* A conversation that runs has the most buttons: what has no room goes to a second line. The words of
   * the check take what is left of theirs. */
  .line.many.many {
    flex-wrap: wrap;
    justify-content: flex-end;
    row-gap: 4px;
    padding-block: 4px;
  }
  .line.many details.checked {
    flex: 100 1 var(--f-head-check);
    max-width: max-content;
  }
  /* Before that go the hour and then what stands on the tab or under the conversation too. */
  @container session (max-width: 880px) {
    .line.many :global(.mark time) {
      display: none;
    }
  }
  @container session (max-width: 760px) {
    .line.many .more {
      display: none;
    }
  }
  @container session (max-width: 680px) {
    .line:has(.checked) .more,
    .line:has(.checked) :global(.mark time) {
      display: none;
    }
  }
  /* The name that is read out stays whole. The tab has the sign of the program; what is left here is
   * whose account it is and the state, and only then the words of the check. */
  @container session (max-width: 560px) {
    .line {
      --control-pad: var(--f-head-narrow-pad);
      --control-letters: var(--f-head-narrow-letters);
    }
    .more {
      display: none;
    }
    .line:not(.many) .about.about.about {
      max-width: 9em;
    }
    /* Before a start nothing else takes the room that is left. */
    .line > .about + :global(button:last-child) {
      margin-left: auto;
    }
    /* Since when it is so gives its room to what it is. */
    .line :global(.mark time) {
      display: none;
    }
    .line :global(details),
    .line :global(.mark) {
      flex-shrink: 1;
    }
    .line :global(.mark) {
      overflow: hidden;
    }
  }
  .line :global(summary) {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  /* What they hold hangs over the session and moves nothing. */
  .checked div,
  .line :global(ol) {
    position: absolute;
    top: 100%;
    z-index: 30;
    margin: 2px 0 0;
    padding: 8px 14px;
    border: 1px solid var(--float-line);
    border-radius: var(--f-float-corner);
    background: var(--float);
    color: var(--text);
    box-shadow: var(--f-float-shadow);
    font: var(--f-small-letters);
  }
  .line :global(ol) {
    padding-left: 32px;
  }
  .checked div {
    right: 8px;
    max-width: calc(100% - 16px);
  }
  .checked span {
    display: block;
    overflow-wrap: anywhere;
  }
  .login {
    font-weight: 600;
    color: var(--wait);
  }
  .news {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0;
    padding: 5px 14px;
    border-bottom: 1px solid var(--line);
    font-size: 13px;
    color: var(--soft);
  }
  .news span {
    flex: 1;
    min-width: 0;
  }
  .late {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px var(--control-space);
    padding: 6px 14px;
  }
  .late p {
    flex: 1 1 260px;
    margin: 0;
  }
  /* The question stands in the corner on the right and what it says covers what is under it: the way out stays left. */
  .late[data-what="asks-key"] p {
    flex-basis: 100%;
  }
  form .late {
    padding: 9px 12px;
    border-radius: var(--f-note-corner);
    background: var(--page);
  }
  /* The way out is seen wherever the page is scrolled to, and the early text stands above it. */
  form .late[data-what="asks-key"] {
    position: sticky;
    bottom: 0;
    z-index: 1;
  }
  .pays {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    align-items: center;
    gap: 2px 14px;
    margin: 0;
    padding: 3px 14px;
    border-bottom: 1px solid var(--line);
    font-size: 13px;
    color: var(--soft);
  }
  .pays b,
  .pays strong {
    color: var(--text);
  }
  .step {
    flex: none;
    display: grid;
    gap: 6px;
    padding: 8px 14px 9px;
    border-left: 5px solid var(--wait);
    border-bottom: 1px solid var(--wait);
    background: color-mix(in srgb, var(--wait) 14%, var(--card));
  }
  .step p {
    margin: 0;
    font-size: 14px;
  }
  .long[open] {
    flex-basis: 100%;
  }
  .account {
    flex: none;
    max-height: 60%;
    overflow: auto;
    margin: 8px 14px;
  }
  /* What he typed hangs over the foot: the button there has to come out from under it. As high as that can be. */
  article:has(:global([data-what="early"][data-seen="true"])) .before-start {
    padding-bottom: 240px;
    scroll-padding-bottom: 240px;
  }
  .before-start .account {
    max-height: none;
    margin: 0;
  }
  .soft,
  dt,
  summary {
    font-size: 13px;
    color: var(--soft);
  }
  .terminal,
  .earlier,
  .talk {
    flex: 1;
    min-height: 140px;
  }
  .talk {
    font: var(--f-half-letters);
  }
  .earlier.none {
    flex: 0 0 140px;
    visibility: hidden;
  }
  /* Over the text from before: as high as its words, and never all of the place. */
  .before-start.above {
    flex: none;
    max-height: 60%;
    padding-block: 10px;
    gap: 8px;
  }
  .rests {
    flex: none;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 14px;
    padding: 6px 12px 0;
  }
  .rests details[open] {
    flex-basis: 100%;
  }
  .note {
    padding: 9px 12px;
    border-radius: var(--f-note-corner);
    background: var(--page);
  }
  summary {
    cursor: pointer;
  }
  dl {
    margin: 8px 0;
    display: grid;
    grid-template-columns: minmax(90px, auto) minmax(0, 1fr);
    gap: 5px 14px;
  }
  dd {
    margin: 0;
    font: 13px/1.5 "Cascadia Mono", Consolas, monospace;
    overflow-wrap: anywhere;
  }
  .bad {
    color: var(--bad);
  }
</style>
