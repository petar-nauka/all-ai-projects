<!-- The trial window: up to four terminal panels side by side. -->
<script lang="ts">
  // By the name of the package, as the real window does it.
  import { closeTerminal, forget, forgetPictures, keepTerminals, lastLines, pasteInto, terminalAt, TerminalPanel, type OpenFile, type Pasted, type SignName } from "desk-terminal-panel";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import Sign from "../../../../theme/signs/Sign.svelte";
  import { formsSwitch } from "../../../files/trial/forms";
  import { lookSwitch } from "./look";

  const PROGRAMS = { powershell: "PowerShell", helper: "Помощна програма", "paste-helper": "Помощна, разбира поставяне", "keys-helper": "Помощна, показва клавишите", "colours-helper": "Помощна, показва 16-те цвята", "screen-helper": "Помощна, рисува целия екран", "agent-helper": "Помощна, рисува като агент", "links-helper": "Помощна, пише адреси и пътища", "failing-helper": "Помощна, приключва веднага с грешка", "failing-late-helper": "Помощна, приключва с грешка след 5 секунди" };
  type Program = keyof typeof PROGRAMS;
  type Panel = {
    n: number;
    program: Program;
    shown: boolean;
    head: boolean;
    /** It was here before the window was closed: its program waits for a press. */
    waits: boolean;
    keep: boolean;
    /** The text from before stays above what the program draws. */
    above: boolean;
    /** Its program is given pictures, as Claude Code and Codex are. */
    pictures: boolean;
  };

  const MOST = 4;
  /** The panels of the last time, in the storage of this trial window alone. */
  const PANELS = "desk-trial-panels";
  function before(): Panel[] {
    try {
      const all: Panel[] = JSON.parse(localStorage.getItem(PANELS) ?? "[]");
      return all.filter((p) => p.program in PROGRAMS).map((p) => ({ ...p, shown: true, waits: true }));
    } catch {
      return [];
    }
  }
  let next = $state<Program>("powershell");
  const earlier = before();
  let panels = $state<Panel[]>(earlier);
  let last = Math.max(0, ...earlier.map((p) => p.n));
  $effect(() => localStorage.setItem(PANELS, JSON.stringify(panels)));

  const add = () => panels.push({ n: ++last, program: next, shown: true, head: true, waits: false, keep: true, above: next === "powershell", pictures: next === "paste-helper" });

  function close(panel: Panel) {
    panels = panels.filter((p) => p !== panel);
    closeTerminal(`trial-${panel.n}`);
    // Here a closed panel does not come back.
    void forget(`trial-${panel.n}`);
    void forgetPictures(`trial-${panel.n}`);
  }

  /** Another program at the same place: it finds the text from before, as a session does that is
   * opened again. Its program waits for a press. */
  function change(panel: Panel, program: Program) {
    if (program === panel.program) return;
    closeTerminal(`trial-${panel.n}`);
    [panel.program, panel.waits] = [program, true];
  }

  let text = $state("Първи ред: ѝ, „кавички“ и № 5\nВтори ред");
  let answer = $state<{ n: number; is: Pasted; at: number } | null>(null);
  const SAYS: Record<Pasted, string> = {
    pasted: "текстът е поставен, Enter не е натиснат.",
    notUnderstood: "програмата не е казала, че разбира поставяне. Нищо не е поставено.",
    notRunning: "няма работеща програма. Нищо не е поставено.",
  };

  async function put({ n }: Panel) {
    answer = { n, is: await pasteInto(`trial-${n}`, text), at: Date.now() };
  }

  /** Whether this window gives the panel its sign; only the script takes it away. */
  let signs = $state(true);

  /** What the real window would open. Here it is only said. */
  let opened = $state("");
  const openAddress = (address: string) => {
    if (opens.refuses) throw new Error(address);
    opened = `Щеше да отвори в браузъра: ${address}`;
  };
  const openFile = ({ path, whole, line, column }: OpenFile) => {
    opened = `Щеше да отвори файла ${path}, ред ${line ?? "не е казан"}, знак ${column ?? "не е казан"}. Целият път: ${whole}`;
  };
  /** Whether this window gives the two; only the script takes them away. */
  let opens = $state({ address: true, file: true, refuses: false });

  /** What the panel tells its window about this terminal. */
  function told(n: number) {
    const { stage, code, waiting, startFailed, earlier } = terminalAt(`trial-${n}`, panels.find((p) => p.n === n)!.program);
    return { stage, code, waiting, startFailed, earlier: !!earlier && "at" in earlier };
  }

  // For the trial by script.
  Object.assign(window, { told, closeTerminal, forget, forgetPictures, keepTerminals, lastLines, signs: (given: boolean) => (signs = given), opens: (address: boolean, file: boolean, refuses = false) => (opens = { address, file, refuses }) });

  // The window waits for the texts, and closes also when the disk does not answer.
  void getCurrentWindow().onCloseRequested(async () => {
    await Promise.race([keepTerminals(), new Promise((r) => setTimeout(r, 5000))]);
  });

  if (!earlier.length) add();
</script>

{#snippet sign(name: SignName, size?: number)}<Sign {name} {size} />{/snippet}

<header>
  <button data-control="quiet" id="add" onclick={add} disabled={panels.length >= MOST}>Нов панел</button>
  <label>с <select id="program" bind:value={next}>
    {#each Object.entries(PROGRAMS) as [name, title] (name)}<option value={name}>{title}</option>{/each}
  </select></label>
  {#each panels as panel (panel.n)}
    <span class="panel" data-panel={panel.n}>
      <label title="Друга програма на същото място: чака „Пусни“ под текста от преди">{panel.n}. <select data-do="program" bind:value={() => panel.program, (program) => change(panel, program)}>
        {#each Object.entries(PROGRAMS) as [name, title] (name)}<option value={name}>{title}</option>{/each}
      </select></label>
      <button data-control="quiet" data-do="show" onclick={() => (panel.shown = !panel.shown)}>{panel.shown ? "Скрий" : "Покажи"}</button>
      <button data-control="quiet" data-do="head" title="С горната лента на панела или с лента на прозореца" onclick={() => (panel.head = !panel.head)}>{panel.head ? "Без лента" : "С лента"}</button>
      <button data-control="quiet" data-do="put" title="Текста от полето долу, без Enter" onclick={() => put(panel)}>Постави</button>
      <button data-control="quiet" data-do="take" title="Последните 200 реда на терминала, в полето долу" onclick={async () => (text = await lastLines(`trial-${panel.n}`, 200))}>Вземи</button>
      <label title="Без отметка нищо от този терминал не се записва"><input type="checkbox" data-do="keep" bind:checked={panel.keep} /> Пази текста</label>
      <label title="След пускане: старият текст остава над новия, или се маха"><input type="checkbox" data-do="above" bind:checked={panel.above} /> Остави стария отгоре</label>
      <label title="Като сесия на Claude Code или Codex: поставена картина се пази като файл и пътят ѝ се поставя"><input type="checkbox" data-do="pictures" bind:checked={panel.pictures} /> Картини</label>
      <button data-control="quiet" data-do="forget" title="Изтрива записания текст на този терминал" onclick={() => forget(`trial-${panel.n}`)}>Забрави</button>
      <button data-control="quiet" data-do="close" onclick={() => close(panel)}>Затвори</button>
    </span>
  {/each}
  <span class="look" {@attach (place) => (lookSwitch(place, true), formsSwitch(place))}></span>
</header>
<p>PowerShell тук е истински и има твоите права: всичко, което напишеш, се изпълнява.</p>
<div class="put">
  <label for="text">Текст за „Постави“:</label>
  <textarea id="text" rows="2" bind:value={text}></textarea>
  <span id="put" role="status" data-answer={answer?.is} data-at={answer?.at}>{answer ? `Панел ${answer.n}: ${SAYS[answer.is]}` : ""}</span>
</div>
<p id="opened" role="status">{opened || "Тук пише какво щеше да отвори прозорецът. Нищо не се отваря наистина."}</p>
<main>
  {#each panels.filter((p) => p.shown) as panel (panel.n)}
    {const terminal = $derived(terminalAt(`trial-${panel.n}`, panel.program))}
    <div data-place={panel.n}>
      {#if !panel.head}
        <!-- What a window does that has a line of its own above the terminal. -->
        <div class="own">
          <span>Лента на прозореца: {terminal.stage}</span>
          {#if terminal.left > 0}<span data-own="left">Още {terminal.left}</span>{/if}
          {#if terminal.problem}<span data-own="problem" role="alert">{terminal.problem}</span>{/if}
          {#if terminal.running}<button data-control="quiet" data-own="interrupt" onclick={() => terminal.interrupt()}>Стоп</button>{/if}
          {#if terminal.canEnd}<button data-control="quiet" data-own="end" onclick={() => terminal.askToEnd()}>Спри</button>{/if}
          {#if terminal.startFailed}<button data-control="main" data-own="fresh" onclick={() => (opened = "Щеше да започне нов разговор.")}>Нов разговор</button>{/if}
          {#if terminal.canStart}<button data-control="main" data-own="start" onclick={() => terminal.start()}>Пусни отново</button>{/if}
        </div>
      {/if}
      <div class="panel-place"><TerminalPanel program={panel.program} place={`trial-${panel.n}`} head={panel.head} waits={panel.waits} keep={panel.keep} earlier={panel.above ? "above" : "away"} pictures={panel.pictures} sign={signs ? sign : undefined} openAddress={opens.address ? openAddress : undefined} openFile={opens.file ? openFile : undefined} /></div>
    </div>
  {:else}
    <p>Няма показан панел.</p>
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
    --control-ink: var(--on-bar);
    --control-ink-over: var(--on-bar);
  }

  p {
    margin: 0;
    padding: 4px 12px;
    color: var(--soft);
  }

  #opened {
    overflow-wrap: anywhere;
    user-select: text;
  }

  .put {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 12px 6px;
  }

  textarea {
    width: 340px;
    resize: vertical;
    font: inherit;
  }

  .panel {
    padding-left: 12px;
    border-left: 1px solid var(--on-bar-soft);
  }

  /* No wider than the name that stood there: with a higher head four terminals lose rows. */
  .panel select {
    field-sizing: content;
    max-width: 7em;
    padding: 0;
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
    gap: 6px;
    min-height: 0;
  }

  main > div {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
  }

  .panel-place {
    flex: 1;
    min-height: 0;
  }

  .own {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 8px;
    padding: 4px 8px;
  }
</style>
