<script lang="ts">
  // The trial window: only a place for the tree and the editor.
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount } from "svelte";
  import { lookSwitch } from "../../terminal/trial/src/look";
  import { Editor, FileTree, forTerminal, ProjectFiles, type Passage, type Recipient, type Session, type TreeFile } from "../src";
  import { read, save } from "../src/bridge";
  import { formsSwitch } from "./forms";

  interface Opened {
    root: number;
    folder: string;
  }

  let files = $state.raw<ProjectFiles | null>(null);
  let folder = $state("");
  let problem = $state("");
  let next = $state.raw<(() => void) | null>(null);
  const unsaved = $derived(files?.docs.unsaved ?? []);
  /** The names of those that are in no draft either. */
  let lacking = $state.raw<string[]>([]);

  // In place of the sessions of the real window. Nothing leaves this page.
  const two: Recipient[] = [
    { id: "1", name: "Статия за водорода", program: "Claude Code", account: "личен (измислен)" },
    { id: "2", name: "Проверка на фактите", program: "Codex", account: "служебен (измислен)" },
  ];
  const unknown: Recipient[] = [{ id: "3", name: "Сесия без програма", program: "", account: "личен (измислен)" }];
  let host = $state<"takes" | "slow" | "one" | "nobody" | "refuses" | "unknown">("takes");
  const recipients = $derived(host === "nobody" ? [] : host === "unknown" ? unknown : host === "one" ? two.slice(0, 1) : two);
  // Those that a file of the tree can go to. The third is only here: two of a kind that take a
  // file in another way.
  const three: Session[] = [
    { ...two[0]!, kind: "terminal" },
    { ...two[1]!, kind: "conversation" },
    { id: "4", name: "Превод на статията", program: "Codex", account: "личен (измислен)", kind: "terminal" },
  ];
  const sessions = $derived(host === "nobody" || host === "unknown" ? [] : host === "one" ? three.slice(0, 1) : three);
  let gave = $state.raw<{ to: Session; file: TreeFile; does: string; exact: string }[]>([]);
  type From = Passage & { path: string };
  let got = $state.raw<{ to: Recipient; text: string; from: From }[]>([]);

  async function answers() {
    if (host === "refuses") throw new Error("Сесията е спряна. (Така отговаря пробният прозорец.)");
    if (host === "slow") await new Promise((r) => setTimeout(r, 2000));
  }

  /** Here the real window calls the panel of the session. */
  async function give(to: Session, file: TreeFile) {
    await answers();
    const [does, exact] =
      to.kind === "terminal"
        ? ["В терминала щеше да се напише, без Enter:", forTerminal(to.program, file, folder)]
        : file.picture
          ? ["В разговора над реда за писане щеше да застане картината:", file.path]
          : ["В реда за писане на разговора щеше да се посочи файлът:", file.path];
    gave = [{ to, file, does, exact }, ...gave];
  }

  async function send(to: Recipient, text: string, from: From) {
    await answers();
    got = [{ to, text, from }, ...got];
  }

  // The made-up sessions also work on the files. What they write goes to the disk past the
  // editor, as from another program, so the panel notices it as it would notice any other.
  const calls = (to: Recipient) => (to.program ? `${to.name} (${to.program})` : to.name);
  async function onDisk(path: string, change: (lines: string[]) => void) {
    const file = await read(files!.root, path);
    if (file.as !== "text") throw new Error("Измислената сесия работи само с текст в UTF-8 до 5 MB.");
    const lines = file.text.split("\n");
    change(lines);
    await save(files!.root, path, file.version, lines.join("\n"));
  }
  const better = (text: string) => text.split("\n").map((line) => (line.trim() ? `${line} (по-ясно)` : line)).join("\n");

  let asked = $state("");
  async function work(what: string) {
    asked = "";
    problem = "";
    const doc = files?.docs.front;
    if (!files || !doc) return void (problem = "Първо отвори файл.");
    try {
      if (what === "changes")
        await onDisk(doc.path, (lines) => {
          const full = lines.flatMap((line, n) => (line.trim() ? [n] : []));
          const two = [full[0] ?? 0, full.at(-1) ?? 0];
          for (const n of new Set(two)) lines[n] = `${lines[n]} (променено от измислена сесия)`;
        });
      else await files.propose({ path: doc.path, by: calls(two[0]!), text: better(doc.state.doc.toString()), original: doc.state.doc.toString() });
    } catch (e) {
      problem = e instanceof Error ? e.message : "Измислената сесия не успя да промени файла.";
    }
  }

  /** An answer to an excerpt. With `moved` the session first adds two lines above it. */
  async function propose({ to, from: { path, ...instead } }: (typeof got)[number], moved: boolean) {
    problem = "";
    try {
      if (moved) {
        await files!.docs.open(path);
        const doc = files!.docs.front!;
        await onDisk(path, (lines) => lines.unshift("Нов ред от измислена сесия.", ""));
        for (let i = 0; i < 100 && !doc.state.doc.line(1).text.startsWith("Нов ред"); i++) await new Promise((r) => setTimeout(r, 50));
      }
      await files!.propose({ path, by: calls(to), text: better(instead.text), instead });
    } catch (e) {
      problem = e instanceof Error ? e.message : "Измислената сесия не успя да промени файла.";
    }
  }

  onMount(() => {
    const stop = getCurrentWindow().onCloseRequested((e) => {
      e.preventDefault();
      void leave(() => void getCurrentWindow().destroy());
    });
    return () => void stop.then((off) => off());
  });

  /** Goes on at once, or after the question about text that is not saved. */
  async function leave(then: () => void) {
    lacking = ((await files?.docs.keepNow()) ?? []).map((d) => d.name);
    if (unsaved.length) next = then;
    else then();
  }

  async function open(command: "choose_folder" | "sample_folder") {
    problem = "";
    try {
      const opened = await invoke<Opened | null>(command, { instead: files?.root ?? null });
      if (!opened) return;
      folder = opened.folder;
      files = new ProjectFiles(opened.root);
      void files.docs.keepDrafts();
    } catch (e) {
      problem = String(e);
    }
  }

  async function answer(what: "save" | "drop" | "stay") {
    const then = next;
    next = null;
    if (what === "stay" || !files) return;
    if (what === "drop" || (await files.docs.saveAll())) then?.();
  }
</script>

<div class="window">
  <header>
    <button data-control="main" id="sample" onclick={() => leave(() => open("sample_folder"))}>Пробна папка</button>
    <button data-control="quiet" id="choose" onclick={() => leave(() => open("choose_folder"))}>Избери папка…</button>
    <span class="folder" title={folder}>{folder}</span>
    <select id="host" bind:value={host} aria-label="Измислени сесии за проба">
      <option value="takes">Две измислени сесии</option>
      <option value="slow">Сесиите отговарят бавно</option>
      <option value="one">Само първата сесия</option>
      <option value="nobody">Няма сесии</option>
      <option value="refuses">Сесиите отказват</option>
      <option value="unknown">Сесия, чиято програма не се знае</option>
    </select>
    {#if files}
      <select id="work" bind:value={asked} onchange={() => work(asked)} aria-label="Какво да направи измислена сесия">
        <option value="" disabled selected>Измислена сесия…</option>
        <option value="changes">променя отворения файл</option>
        <option value="proposes">предлага нов текст на файла</option>
      </select>
    {/if}
    {#if problem}<span class="bad" role="alert">{problem}</span>{/if}
    <span class="look" {@attach (place) => (lookSwitch(place), formsSwitch(place))}></span>
  </header>
  {#if files}
    {#key files}
      <div class="places">
        <FileTree {files} {sessions} {give} />
        <Editor {files} {recipients} {send} />
      </div>
    {/key}
    {#if got.length || gave.length}
      <section class="got" aria-label="Какво получи прозорецът">
        <b>Това получи пробният прозорец. Не е изпратено на никого.</b>
        {#each gave as { to, file, does, exact }, i (gave.length - i)}
          <div data-gave={to.id} data-file={file.path}>
            <span>До: {[to.name, to.program, to.account].filter(Boolean).join(", ")}. {does}</span>
            <pre>{exact}</pre>
          </div>
        {/each}
        {#each got as { to, text }, i (got.length - i)}
          <div data-got={to.id}>
            <span>До: {[to.name, to.program, to.account].filter(Boolean).join(", ")}</span>
            <button data-control="quiet" data-answer="fits" onclick={() => propose(got[i]!, false)}>Отговори с предложение</button>
            <button data-control="quiet" data-answer="moved" onclick={() => propose(got[i]!, true)}>Премести откъса и предложи</button>
            <pre>{text}</pre>
          </div>
        {/each}
      </section>
    {/if}
  {:else}
    <div class="start">
      <h1>Проба на файловете и редактора</h1>
      <p>Започни с „Пробна папка“. Тя е направена само за проби.</p>
      <p>Редакторът записва наистина. В папка, която избереш сам, промените са истински.</p>
    </div>
  {/if}
</div>

{#if next}
  <dialog {@attach (d) => d.showModal()} oncancel={() => answer("stay")} aria-label="Незаписан текст">
    <p>Незаписан текст има в: {unsaved.map((d) => `„${d.name}“`).join(", ")}.</p>
    {#if lacking.length < unsaved.length}
      <p>Без запис той остава като чернова и ще е тук, когато отвориш папката отново.</p>
    {/if}
    {#if lacking.length}
      <p class="bad">Няма чернова и ще се загуби: {lacking.map((n) => `„${n}“`).join(", ")}.</p>
    {/if}
    <div>
      <button data-control="quiet" data-leave="save" onclick={() => answer("save")}>Запиши всичко</button>
      <button data-control="quiet" data-leave="drop" onclick={() => answer("drop")}>Продължи без запис</button>
      <button data-control="quiet" data-leave="stay" onclick={() => answer("stay")}>Остани</button>
    </div>
  </dialog>
{/if}

<style>
  .window {
    height: 100%;
    display: grid;
    grid-template: auto minmax(0, 1fr) auto / minmax(0, 1fr);
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    padding: 8px 12px;
    color: var(--on-bar);
    background: var(--bar);
    --control-ink: var(--on-bar);
    --control-ink-over: var(--on-bar);
  }
  select {
    order: 1;
    padding: 4px 8px;
    border: 1px solid var(--line);
    border-radius: 6px;
    color: var(--text);
    background: var(--card);
  }
  #work {
    width: 158px;
  }
  .look {
    order: 2;
    display: flex;
    gap: 12px;
    white-space: nowrap;
  }
  .got {
    max-height: 190px;
    padding: 8px 14px;
    overflow: auto;
    border-top: 2px solid var(--accent);
    font-size: 13px;
    background: var(--card);
  }
  .got div {
    margin-top: 6px;
  }
  .got button {
    margin-left: 8px;
  }
  pre {
    margin: 2px 0 0;
    padding: 6px 10px;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    font: 13px/1.45 "Cascadia Mono", Consolas, monospace;
    background: var(--page);
  }
  .folder {
    flex: 1 1 60px;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--on-bar-soft);
  }
  header .bad {
    color: var(--bad);
  }
  .places {
    display: grid;
    /* As wide as in the window of Project Desk: 280 of 1280, 160 of 720. */
    grid-template-columns: clamp(160px, 22vw, 320px) minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    gap: 1px;
    min-height: 0;
    background: var(--line);
  }
  .start {
    padding: 40px;
  }
  h1 {
    margin: 0 0 12px;
    font-size: 22px;
  }
  dialog {
    max-width: 520px;
    border: 1px solid var(--float-line, var(--line));
    border-radius: 10px;
    color: var(--text);
    background: var(--float, var(--card));
  }
  dialog .bad {
    color: var(--bad);
  }
  dialog::backdrop {
    background: var(--shadow, #0003);
  }
  dialog div {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
  }
</style>
