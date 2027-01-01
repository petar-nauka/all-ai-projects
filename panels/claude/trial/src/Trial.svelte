<!-- The trial window: conversations as tabs. Only the one in front is on the page. -->
<script lang="ts">
  // By the name of the package, as the real window does it.
  import { emit } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { addPicture, ClaudePanel, closeConversation, type SignName, conversationAt, conversations, forgetConversation, handOver, keepConversations, nameFile, putInto, type Standing, takeBack, watchConversations } from "desk-claude-panel";
  import Sign from "../../../../theme/signs/Sign.svelte";
  import { formsSwitch } from "../../../files/trial/forms";
  import { lookSwitch } from "../../../terminal/trial/src/look";

  const PLAYS = {
    answer: "Отговор и какво е направил Claude",
    echo: "Повтаря каквото напишеш",
    allow: "Искане: разреши го, откажи го или го остави",
    question: "Въпрос с избор",
    long: "Дълъг отговор: спри го по средата",
    fail: "Ход, който не успява",
    login: "Няма вход в акаунта",
    crash: "Claude Code спира по средата",
    retry: "Услугата е претоварена и той опитва пак",
    helper: "Помощник на Claude говори",
    withdrawn: "Искане, което Claude сам взема обратно",
    odd: "Искане, на което няма отговор тук",
    strange: "Редове, които не се познават",
    broken: "Счупен ред",
    mode: "Режим, в който не те пита",
    who: "Кой разрешава: пиши works, allow, blocked, background или plans",
    whonot: "„Claude сам“ го няма за този модел",
    whomodel: "С модела haiku „Claude сам“ пада",
    wholate: "Claude Code не потвърждава кой разрешава",
    whounnamed: "Claude Code не казва режима си",
    flag: "Claude Code не тръгва",
    missing: "Компютър без Claude Code",
    model: "Модел, усилие и команди с „/“",
    steady: "Дълъг ход, който свършва добре: „На опашка“ и „Добави сега“",
    near: "Лимитът е към края си",
    reached: "Лимитът е стигнат",
    forgotten: "След затваряне Claude Code вече няма разговора",
    trust: "Нова папка: пита преди пускането",
    known: "Разговорът досега е бил само в терминал",
    another: "В терминала започва друг разговор",
    words: "Думата избира какво става (за скрипта)",
  };
  type Play = keyof typeof PLAYS;
  type Tab = {
    n: number;
    play: Play;
    /** Names its folders, also for the next window. */
    key: number;
    /** It was here before the window was closed: nothing starts before a press. */
    waits: boolean;
    keep: boolean;
  };
  /** The tabs of the last time, in the storage of this trial window alone. */
  const TABS = "desk-claude-trial-tabs";
  function before(): Tab[] {
    if ((window as { trialIsFresh?: boolean }).trialIsFresh) return [];
    try {
      const all: Tab[] = JSON.parse(localStorage.getItem(TABS) ?? "[]");
      return all.filter((t) => t.play in PLAYS).map((t) => ({ ...t, waits: true }));
    } catch {
      return [];
    }
  }
  const earlier = before();

  let last = Math.max(0, ...earlier.map((t) => t.n));
  /** Whether the next one is kept on the disk. */
  let keep = $state(true);
  let next = $state<Play>("answer");
  let tabs = $state<Tab[]>(earlier);
  let front = $state(earlier.at(-1)?.n ?? 0);
  $effect(() => localStorage.setItem(TABS, JSON.stringify(tabs)));
  let all = $state.raw<Standing[]>([]);
  /** Whether this window has the line above the conversation, and the panel has no head. */
  let own = $state(false);
  /** What the check of the account would say in the real window, before each start. */
  let confirmed = $state(true);
  $effect(() => void emit("trial-account", confirmed));
  const waiting = $derived(Object.fromEntries(all.map((c) => [c.place, c.waiting])));
  const failed = $derived(new Set(all.filter((c) => c.last === "failed" || c.last === "lost").map((c) => c.place)));
  const place = (n: number) => `trial-${n}`;
  const above = $derived(conversationAt(place(front)));

  function add() {
    tabs.push({ n: ++last, play: next, key: Date.now(), waits: false, keep });
    front = last;
  }

  async function close(tab: Tab) {
    tabs = tabs.filter((t) => t !== tab);
    if (front === tab.n) front = tabs.at(-1)?.n ?? 0;
    await closeConversation(place(tab.n));
    // Here a closed tab does not come back.
    await forgetConversation(place(tab.n));
  }

  // ---- Both sides of a terminal, played by one button. No terminal and no program is started by it. ----
  const handed = $derived(new Set(all.filter((c) => c.handed).map((c) => c.place)));
  /** What the bridge said: the number for the terminal, or why not. */
  let terminal = $state<{ place: string; words: string } | null>(null);
  function cross(at: string) {
    const back = handed.has(at);
    const done = back
      ? takeBack(at).then(() => "Върнат е. Тук нищо не е тръгнало само: натисни „Продължи“.")
      : handOver(at).then((number) => `Предаден е. В истинския прозорец тук се отваря терминал с claude --resume ${number}`);
    void done.catch(String).then((words) => (terminal = { place: at, words }));
  }

  // The window waits for what is typed, and closes also when the disk does not answer.
  void getCurrentWindow().onCloseRequested(async () => {
    await Promise.race([keepConversations().catch(() => []), new Promise((r) => setTimeout(r, 5000))]);
  });

  $effect(() => watchConversations((now) => (all = now)));

  // For the script: what the window can call.
  Object.assign(window, { desk: { addPicture, conversationAt, nameFile, putInto, conversations, standing: () => all } });
</script>

{#snippet sign(name: SignName, size?: number)}<Sign {name} {size} />{/snippet}
{#snippet first()}Това е проба: Claude Code като разговор още не е изпитван с истинския. Всяко съобщение се брои към абонамента ти.{/snippet}
{#snippet login()}<p>Claude Code няма вход в акаунта. Виж проверката на акаунта над разговора.</p>{/snippet}

<header>
  <label>Сцена: <select id="play" bind:value={next}>
    {#each Object.entries(PLAYS) as [name, title] (name)}<option value={name}>{title}</option>{/each}
  </select></label>
  <button id="add" data-control="main" onclick={add}>Отвори разговор</button>
  {#each tabs as tab (tab.n)}
    <span class={["tab", { front: tab.n === front }]} data-tab={tab.n}>
      <button data-control="quiet" data-do="front" onclick={() => (front = tab.n)}>
        {tab.n}. {PLAYS[tab.play]}{#if waiting[place(tab.n)]}{" "}<b data-waits>● чака теб</b>{:else if failed.has(place(tab.n))}{" "}<b data-failed>✕ грешка</b>{:else if handed.has(place(tab.n))}{" "}<b data-handed>⇄ в терминал</b>{/if}
      </button>
      <button data-control="sign" data-do="close" aria-label="Затвори разговора" title="Затвори разговора" onclick={() => close(tab)}><Sign name="close" /></button>
    </span>
  {/each}
  <label title="Важи за следващия разговор, който отвориш. Без отметка нищо от него не се записва."><input id="keep" type="checkbox" bind:checked={keep} /> Пази разговора след затваряне</label>
  <label title="Без отметка: редът над разговора и думите за пробата и за входа са на панела."><input id="own" type="checkbox" bind:checked={own} /> Редът горе е на прозореца</label>
  <label title="Без отметка прозорецът не дава Claude Code да тръгне, както при непотвърден акаунт."><input id="confirmed" type="checkbox" bind:checked={confirmed} /> Акаунтът е потвърден</label>
  {#if front}
    <button id="terminal" data-control="quiet" title="Играе това, което ще прави истинският прозорец. Не се отваря терминал и не тръгва програма." onclick={() => cross(place(front))}>{handed.has(place(front)) ? "Върни от терминала" : "Предай на терминал"}</button>
  {/if}
  <span class="look" {@attach (place) => (lookSwitch(place), formsSwitch(place))}></span>
</header>
<p data-is="played">Тук не говори истинският Claude Code, а програма, която го играе. Нищо не се изтрива, не се променя и не се изпраща.</p>
{#if terminal?.place === place(front)}<p data-is="terminal" role="status">{terminal.words}</p>{/if}
<main>
  {#each tabs.filter((t) => t.n === front) as tab (tab.n)}
    {#if own}
      <div class="own">
        <b data-own="state" data-mark={above.state?.mark}>{above.state?.words ?? "—"}</b>
        <span data-own="model">{above.model}</span>
        <button data-control="quiet" data-own="details" aria-expanded={above.details} onclick={() => (above.details = !above.details)}>Подробности</button>
        {#if above.canEnd}<button data-control="quiet" data-own="end" onclick={() => above.askToEnd()}>Спри процеса</button>{/if}
        {#if above.canGoOn}<button data-control="main" data-own="go-on" onclick={() => above.goOn()}>Продължи</button>{/if}
        {#if above.canStart}<button data-control="quiet" data-own="start" onclick={() => above.start()}>Нов разговор</button>{/if}
      </div>
    {/if}
    <div class="talk"><ClaudePanel program={`${tab.play}@${tab.key}`} place={place(tab.n)} waits={tab.waits} keep={tab.keep} head={!own} {sign} first={own ? first : undefined} login={own ? login : undefined} /></div>
  {:else}
    <p>Избери сцена, натисни „Отвори разговор“ и напиши няколко думи.</p>
  {/each}
</main>

<style>
  :global(#app) {
    display: flex;
    flex-direction: column;
  }

  #terminal {
    --control-ink: var(--on-bar);
    --control-edge: var(--on-bar-soft);
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 12px;
    padding: 8px 12px;
    background: var(--bar);
    color: var(--on-bar);
  }

  p {
    margin: 0;
    padding: 4px 12px;
    color: var(--soft);
  }

  /* The smallest window is for the panel. */
  @media (max-height: 500px) {
    header + p,
    label:has(#own, #keep, #confirmed) {
      display: none;
    }
  }

  .tab {
    --control-ink: var(--on-bar);
    --control-edge: transparent;
    display: flex;
    align-items: center;
    border: 1px solid var(--on-bar-soft);
    border-radius: 6px;
  }

  .tab.front {
    border-color: var(--bar-mark);
  }

  .look {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 12px;
    margin-left: auto;
  }

  main {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
  }

  .talk {
    flex: 1;
    min-height: 0;
  }

  .own {
    display: flex;
    gap: 12px;
    padding: 4px 12px;
    border-bottom: 1px solid var(--line);
  }
</style>
