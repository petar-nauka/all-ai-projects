<!-- The trial window: conversations as tabs. Only the one in front is on the page. -->
<script lang="ts">
  // By the name of the package, as the real window does it.
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { addPicture, closeConversation, CodexPanel, type OpenFile, type SignName, conversationAt, conversations, forgetConversation, keepConversations, nameFile, putInto, type Standing, watchConversations } from "desk-codex-panel";
  import Sign from "../../../../theme/signs/Sign.svelte";
  import { formsSwitch } from "../../../files/trial/forms";
  import { lookSwitch } from "../../../terminal/trial/src/look";

  const PLAYS = {
    given: "Файл или картина от дървото",
    past: "По-ранни разговори",
    "past-said": "По-ранни разговори: търсене в казаното",
    "past-many": "По-ранни разговори: петстотин",
    "past-none": "По-ранни разговори: няма",
    "past-old": "По-ранни разговори: Codex не дава списък",
    "past-fails": "По-ранни разговори: списъкът не се чете",
    "past-stray": "По-ранни разговори: Codex дава и чужди",
    "past-words": "По-ранни разговори (за скрипта)",
    review: "Преглед: пет забележки",
    "review-none": "Преглед: нищо не е намерено",
    "review-nowhere": "Преглед: папка без хранилище",
    "review-same": "Преглед: нищо не е променено",
    "review-out": "Преглед: път извън проекта",
    "review-fails": "Преглед, който не успява",
    "review-long": "Преглед, който чака да го спреш",
    "review-odd": "Преглед: забележка в друга форма",
    "review-words": "Преглед: само думи, без списък",
    "review-blind": "Преглед без защитата за Windows",
    "review-crash": "Преглед, в който Codex спира",
    "review-heap": "Преглед: двеста забележки",
    more: "Трите нови неща",
    late: "Добавката идва късно",
    little: "Остава малко от лимита",
    reached: "Лимитът е стигнат",
    unlimited: "Акаунт без лимит",
    unread: "Лимитът не се чете",
    told: "Codex сам казва лимита",
    thousand: "Проект с много файлове",
    unfound: "Файловете не се търсят",
    answer: "Отговор с таблица и код",
    bad: "Отговор, който опитва нещо",
    big: "Отговор от 200 KB",
    many: "Отговор на 2000 части",
    lists: "Codex не дава списъците",
    reroute: "Друг модел поема хода",
    gone: "Избраният модел вече го няма",
    command: "Искане: да изтрие папка",
    hidden: "Искане: команда със скрит знак",
    files: "Искане: да промени файлове",
    network: "Искане: достъп до мрежата",
    permissions: "Искане: повече права",
    question: "Въпрос с избор",
    form: "MCP сървър иска отговор с думи",
    unknown: "Въпрос, на който няма отговор тук",
    long: "Дълъг отговор",
    steps: "Дълъг ход с десет стъпки",
    "steps-fail": "Ход с десет стъпки, който се проваля по средата",
    queue: "На опашка: тръгва, когато ходът свърши",
    "queue-stop": "На опашка: натисни „Спри хода“ и съобщението остава",
    "steps-words": "Стъпки и опашка (за скрипта)",
    echo: "Повтаря каквото напишеш",
    "by-words": "Думата избира какво става (за скрипта)",
    account: "Някой сменя акаунта",
    bare: "Акаунт с липсващи данни",
    nobody: "Никой не е влязъл",
    crash: "Codex спира внезапно",
    fail: "Ходът завършва с грешка",
    later: "Codex опитва пак и не успява",
    "fail-limit": "Ходът спира: лимитът е стигнат",
    "fail-network": "Ходът спира: няма връзка",
    who: "Кой разрешава: думата избира какво иска Codex",
    "who-forbidden": "Кой разрешава: Codex отказва избора",
    trust: "Настройки на проекта за Codex: пита",
    "trust-unread": "Настройки на проекта за Codex: не всичко се чете",
    "who-replaced": "Кой разрешава: Codex го сменя с друг",
    strange: "Непознати съобщения",
    reviewer: "Codex иска сам да разрешава",
    version: "Друга версия на Codex",
    newer: "По-нова версия на Codex, неизпробвана",
  };
  /** What the tree of files would give. The last ones are refused, each for its own reason. */
  const GIVEN = {
    "снимки/Изгрев.png": "картина: Изгрев.png",
    "снимки/Изгрев 2.png": "картина: Изгрев 2.png",
    "план за снимките.md": "файл: план за снимките.md",
    "бележки/списък.md": "файл: бележки/списък.md",
    "снимки/списък.md": "файл със същото име: снимки/списък.md",
    "снимки/договор.png": "само се казва картина: договор.png",
    "снимки/огромна.png": "над 8 MB: огромна.png",
    "../Друг проект/чужда.png": "картина от друга папка",
    "връзка/чужда.png": "картина зад връзка навън",
    "връзка/чужда бележка.md": "файл зад връзка навън",
    ".env": "ключове: .env",
  };
  let given = $state<string>("снимки/Изгрев.png");
  let answer = $state("");
  /** As the window of Project Desk does it after the card of the tree. */
  async function give(path: string) {
    answer = "";
    try {
      const said = await (/\.(png|jpe?g|gif|webp)$/i.test(path) ? addPicture : nameFile)(place(front), path);
      answer = said === "put" ? "Дадено е на разговора. Нищо не е изпратено." : "Codex не работи тук.";
    } catch (e) {
      answer = (e as Error).message;
    }
  }

  /** The name that the window gives the account; the other scenes show what Codex says of it. */
  const NAMED: Record<string, string> = { answer: "Codex Работа", lists: "Codex Работа", crash: "Codex Работа" };
  type Play = keyof typeof PLAYS;
  type Tab = {
    n: number;
    play: Play;
    /** Names its folder, also for the next window. */
    key: number;
    /** It was here before the window was closed: nothing starts before a press. */
    waits: boolean;
    keep: boolean;
    /** The account that it is opened with the next time, and the one of this time. */
    other: boolean;
    now: boolean;
  };
  /** The tabs of the last time, in the storage of this trial window alone. */
  const TABS = "desk-codex-trial-tabs";
  function before(): Tab[] {
    if ((window as { trialIsFresh?: boolean }).trialIsFresh) return [];
    try {
      const all: Tab[] = JSON.parse(localStorage.getItem(TABS) ?? "[]");
      return all.filter((t) => t.play in PLAYS).map((t) => ({ ...t, waits: true, now: t.other }));
    } catch {
      return [];
    }
  }
  const earlier = before();
  const NAMES = { work: "Codex Работа", other: "Codex Лична" };

  let last = Math.max(0, ...earlier.map((t) => t.n));
  /** Whether the next one is kept on the disk. */
  let keep = $state(true);
  let next = $state<Play>("more");
  let tabs = $state<Tab[]>(earlier);
  let front = $state(earlier.at(-1)?.n ?? 0);
  $effect(() => localStorage.setItem(TABS, JSON.stringify(tabs)));
  let all = $state.raw<Standing[]>([]);
  /** Whether this window has the line above the conversation, and the panel has no head. */
  let own = $state(false);
  /** Whether this window gives the panel its signs; only the script takes them away. */
  let signs = $state(true);
  /** What the editor of the real window would open. */
  let opened = $state<Parameters<OpenFile>[0] | null>(null);
  const waiting = $derived(Object.fromEntries(all.map((c) => [c.place, c.waiting])));
  const failed = $derived(new Set(all.filter((c) => c.last === "failed" || c.last === "lost").map((c) => c.place)));
  const place = (n: number) => `trial-${n}`;
  const above = $derived(conversationAt(place(front)));

  function add() {
    tabs.push({ n: ++last, play: next, key: Date.now(), waits: false, keep, other: false, now: false });
    front = last;
  }

  async function close(tab: Tab) {
    tabs = tabs.filter((t) => t !== tab);
    if (front === tab.n) front = tabs.at(-1)?.n ?? 0;
    await closeConversation(place(tab.n));
    // Here a closed tab does not come back.
    await forgetConversation(place(tab.n));
  }

  // The window waits for what is typed, and closes also when the disk does not answer.
  void getCurrentWindow().onCloseRequested(async () => {
    await Promise.race([keepConversations().catch(() => []), new Promise((r) => setTimeout(r, 5000))]);
  });

  $effect(() => watchConversations((now) => (all = now)));

  // For the script: what the window can call, and how often it was told.
  let told = -1;
  $effect(() => {
    if (all) told++;
  });
  Object.assign(window, { desk: { addPicture, conversationAt, nameFile, putInto, conversations, told: () => told, standing: () => all, signs: (given: boolean) => (signs = given) } });
</script>

{#snippet sign(name: SignName, size?: number)}<Sign {name} {size} />{/snippet}

<header>
  <label>Сцена: <select id="play" bind:value={next}>
    {#each Object.entries(PLAYS) as [name, title] (name)}<option value={name}>{title}</option>{/each}
  </select></label>
  <button id="add" data-control="main" onclick={add}>Отвори разговор</button>
  {#each tabs as tab (tab.n)}
    <span class={["tab", { front: tab.n === front }]} data-tab={tab.n}>
      <button data-control="quiet" data-do="front" onclick={() => (front = tab.n)}>
        {tab.n}. {PLAYS[tab.play]}{#if waiting[place(tab.n)]}{" "}<b data-waits>● чака теб</b>{:else if failed.has(place(tab.n))}{" "}<b data-failed>✕ грешка</b>{/if}
      </button>
      <button data-control="sign" data-do="close" aria-label="Затвори разговора" title="Затвори разговора" onclick={() => close(tab)}><Sign name="close" /></button>
    </span>
  {/each}
  <label title="Важи за следващия разговор, който отвориш. Без отметка нищо от него не се записва."><input id="keep" type="checkbox" bind:checked={keep} /> Пази разговора след затваряне</label>
  {#each tabs.filter((t) => t.n === front && t.keep) as tab (tab.n)}
    <label title="Следващия път прозорецът ще отвори този разговор с другия измислен акаунт"><input id="other" type="checkbox" checked={tab.other !== tab.now} onchange={() => (tab.other = !tab.other)} /> Другия път с акаунта „{tab.now ? NAMES.work : NAMES.other}“</label>
  {/each}
  <label><input id="own" type="checkbox" bind:checked={own} /> Редът горе е на прозореца</label>
  <span class="look" {@attach (place) => (lookSwitch(place), formsSwitch(place))}></span>
</header>
<p>Тук не говори истинският Codex, а програма, която го играе. Нищо не се изтрива, не се променя и не се изпраща.</p>
{#if opened}
  <p class="opened" data-is="opened" role="status">Редакторът щеше да отвори <b>{opened.path}</b> на ред <b>{opened.line}</b>. <button data-control="quiet" onclick={() => (opened = null)}>Скрий</button></p>
{/if}
{#if tabs.some((t) => t.n === front && t.play === "given")}
  <p class="give">
    <label>От дървото: <select id="given" bind:value={given}>
      {#each Object.entries(GIVEN) as [path, title] (path)}<option value={path}>{title}</option>{/each}
    </select></label>
    <button id="give" data-control="quiet" onclick={() => give(given)}>Дай на разговора</button>
    <span data-is="given" role="status">{answer}</span>
  </p>
{/if}
<main>
  {#each tabs.filter((t) => t.n === front) as tab (tab.n)}
    {#if own}
      <div class="own">
        <b data-own="state" data-mark={above.state?.mark}>{above.state?.words ?? "—"}</b>
        <span data-own="account" class={{ warns: above.account?.warns }}>{above.account?.words}</span>
        <span data-own="model">{above.model}</span>
        <button data-control="quiet" data-own="past" aria-haspopup="dialog" aria-expanded={above.pastOpen} onclick={() => (above.pastOpen = !above.pastOpen)}>По-ранни разговори</button>
        <button data-control="quiet" data-own="details" aria-expanded={above.details} onclick={() => (above.details = !above.details)}>Подробности</button>
        {#if above.canEnd}<button data-control="quiet" data-own="end" onclick={() => above.askToEnd()}>Спри процеса</button>{/if}
        {#if above.canStart}<button data-control="main" data-own="start" onclick={() => above.start()}>Пусни отново</button>{/if}
      </div>
    {/if}
    <div class="talk"><CodexPanel program={`${tab.play}@${tab.key}${tab.now ? "+other" : ""}`} place={place(tab.n)} waits={tab.waits} keep={tab.keep} account={tab.now ? NAMES.other : NAMED[tab.play]} head={!own} sign={signs ? sign : undefined} openFile={(file) => (opened = file)} /></div>
  {:else}
    <p>Избери сцена и натисни „Отвори разговор“.</p>
  {/each}
</main>

<style>
  :global(#app) {
    display: flex;
    flex-direction: column;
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

  .give {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 12px;
  }

  .opened {
    background: var(--chosen, light-dark(#dff2ea, #21392f));
    color: var(--on-chosen, inherit);
  }

  /* The smallest window is for the panel. */
  @media (max-height: 500px) {
    header + p,
    label:has(#own, #keep, #other) {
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

  .tab b {
    color: var(--bar-mark);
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

  .own .warns {
    color: var(--bad);
  }
</style>
