<script lang="ts">
  import { tick, untrack } from "svelte";
  import Sign from "../../../theme/signs/Sign.svelte";
  import { inForce } from "../../keys/src/force.svelte";
  import { fromHere } from "../../keys/src/late";
  import { explain, howOpens, openFile, openFolder, showInFolder, wholePath, type Kind } from "./bridge";
  import Delete from "./Delete.svelte";
  import GiveFile from "./GiveFile.svelte";
  import { canBeGiven, fileOf, type TreeFile } from "./giving";
  import type { ProjectFiles } from "./index";
  import Menu from "./Menu.svelte";
  import type { Doc } from "./docs.svelte";
  import { oneEnding, refusal } from "./names";
  import OpenUnsaved from "./OpenUnsaved.svelte";
  import { choices, copied, notDone, type Known } from "./outside";
  import { nameOf, size, split } from "./paths";
  import type { Session } from "./recipient";
  import SearchInside from "./SearchInside.svelte";
  import type { Line } from "./tree.svelte";
  import { W } from "./words";

  interface Given {
    files: ProjectFiles;
    /** The sessions that can get a file now. With none, or without `give`, the menu does not offer
     * it. */
    sessions?: Session[];
    /** Puts the file where the reader writes to this session, and sends nothing. It returns when
     * the session has it, and throws an `Error` whose words the reader sees when it did not take it.
     * `waits` says, when the session has it, whether the reader still waits for it: only then it
     * comes to the front. */
    give?: (to: Session, file: TreeFile, waits: () => boolean) => Promise<void> | void;
  }
  let { files, sessions = [], give }: Given = $props();

  const ROW = 26;
  const SPARE = 6;

  const tree = $derived(files.tree);
  const lines = $derived(tree.lines);
  let top = $state(0);
  let height = $state(0);
  const first = $derived(Math.max(0, Math.floor(top / ROW) - SPARE));
  const shown = $derived(
    lines.slice(first, Math.ceil((top + height) / ROW) + SPARE).map((line, i) => ({
      line,
      open: line.row?.kind === "folder" ? tree.isOpen(line.path) : undefined,
      y: `translateY(${(first + i) * ROW}px)`,
      indent: `${8 + line.depth * 16}px`,
    })),
  );

  let list: HTMLElement;
  /** `at`: the folder for something new, or what is renamed. It stays, whatever other programs do. */
  let naming = $state<{ what: "file" | "folder" | "rename"; name: string; at: string; ending: string } | null>(null);
  const refused = $derived(naming && refusal(naming.name));
  /** The name was given, and the program has not answered yet. */
  let making = $state(false);
  let problem = $state<string | null>(null);
  let menu = $state<{ of: "row" | "tools"; x: number; y: number } | null>(null);
  /** What the question is about. */
  let deleting = $state.raw<{ path: string; kind: Kind } | null>(null);
  /** The file that a session is chosen for, and what became of the last one. */
  let giving = $state.raw<TreeFile | null>(null);
  let given = $state<string | null>(null);
  /** What would become of the file that the menu is on, when it is known. */
  let known = $state<Known>(null);
  /** The tab with text that is not saved, whose file is to open in another program. */
  let leaving = $state.raw<Doc | null>(null);
  /** The next event for a menu comes from the keyboard, which has already opened it. */
  let byKey = false;

  $effect(() => {
    const now = tree;
    untrack(() => {
      now.start();
      naming = problem = menu = deleting = giving = given = leaving = null;
      // The whole height exists only after the rows are known.
      void tick().then(() => list && (list.scrollTop = now.top));
    });
  });

  // Only while the tree is on the page. What changes meanwhile shows when it comes back.
  $effect(() => {
    const { shown } = tree;
    const now = tree;
    return untrack(() => now.watch(shown));
  });

  function scrolled() {
    top = tree.top = list.scrollTop;
  }

  async function attempt(work: () => Promise<unknown>) {
    problem = null;
    try {
      await work();
      return true;
    } catch (e) {
      problem = explain(e);
      return false;
    }
  }

  function show(index: number) {
    const at = index * ROW;
    if (at < list.scrollTop) list.scrollTop = at;
    else if (at + ROW > list.scrollTop + list.clientHeight) list.scrollTop = at + ROW - list.clientHeight;
  }

  function use(line: Line) {
    if (!line.row) return;
    tree.selected = line.path;
    problem = null;
    if (line.row.broken) problem = W.tree.brokenRename;
    else if (line.row.kind === "file") void files.docs.open(line.path);
    else if (line.row.kind === "link") problem = W.tree.linkStays;
    else if (tree.isOpen(line.path)) tree.closeFolder(line.path);
    else void tree.openFolder(line.path);
  }

  function choose(index: number, step: 1 | -1) {
    let i = Math.max(0, Math.min(lines.length - 1, index));
    while (lines[i]?.note !== undefined) i += step;
    const line = lines[i];
    if (!line) return;
    tree.selected = line.path;
    show(i);
  }

  $effect(() => {
    // The word about the last file goes with the next step in the tree.
    void tree.selected;
    given = null;
  });

  function keys(e: KeyboardEvent) {
    byKey = e.key === "ContextMenu" || (e.key === "F10" && e.shiftKey);
    if (byKey) {
      e.preventDefault();
      const row = list.querySelector(".row.chosen") ?? list;
      const { left, top, bottom } = row.getBoundingClientRect();
      return openMenu(left + 24, row === list ? top + 8 : bottom);
    }
    const own = { "tree.rename": () => void begin("rename"), "tree.delete": ask }[inForce.find(e, "tree") ?? ""];
    if (own) {
      e.preventDefault();
      return own();
    }
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    const at = lines.findIndex((l) => l.path === tree.selected);
    const line = lines[at];
    const page = Math.max(1, Math.floor(height / ROW) - 1);
    const folder = line?.row?.kind === "folder";
    const moves: Record<string, () => void> = {
      ArrowDown: () => choose(at + 1, 1),
      ArrowUp: () => choose(at < 0 ? 0 : at - 1, -1),
      PageDown: () => choose(at + page, 1),
      PageUp: () => choose(at - page, -1),
      Home: () => choose(0, 1),
      End: () => choose(lines.length - 1, -1),
      ArrowRight: () => {
        if (!line || !folder) return;
        if (tree.isOpen(line.path)) choose(at + 1, 1);
        else void tree.openFolder(line.path);
      },
      ArrowLeft: () => {
        if (!line) return;
        if (folder && tree.isOpen(line.path)) return tree.closeFolder(line.path);
        const parent = lines.findLastIndex((l, i) => i < at && l.depth < line.depth);
        if (parent >= 0) choose(parent, -1);
      },
      Enter: () => line && use(line),
    };
    const move = moves[e.key];
    if (!move) return;
    e.preventDefault();
    move();
  }

  async function begin(what: "file" | "folder" | "rename") {
    problem = null;
    if (what === "rename" && !tree.selected) return;
    const line = lines.find((l) => l.path === tree.selected);
    if (what === "rename" && line && stays(line)) {
      naming = null;
      problem = W.tree.gitNotRenamed;
      return;
    }
    const name = what === "rename" ? nameOf(tree.selected!) : what === "file" ? W.tree.nameOfFile : W.tree.nameOfFolder;
    const folder = what === "folder" || (what === "rename" && line?.row?.kind === "folder");
    const ending = folder ? "" : split(name)[1];
    naming = { what, name, at: what === "rename" ? tree.selected! : tree.target, ending };
    await tick();
    const input = document.querySelector<HTMLInputElement>("#desk-files-name");
    input?.focus();
    // The extension stays, unless it is changed on purpose.
    input?.setSelectionRange(0, name.length - ending.length);
  }

  const stays = (line: Line) => nameOf(line.path).toLowerCase() === ".git";

  function ask() {
    const line = lines.find((l) => l.path === tree.selected);
    if (!line?.row) return;
    naming = problem = null;
    if (line.row.broken) problem = W.tree.brokenDelete;
    else if (stays(line)) problem = W.tree.gitNotDeleted;
    else deleting = { path: line.path, kind: line.row.kind };
  }

  async function hand(to: Session, file: TreeFile) {
    given = problem = null;
    const [at, card] = [files, giving];
    try {
      await give!(to, file, () => giving === card);
      if (at === files) given = W.tree.given(nameOf(file.path), to.name);
      return null;
    } catch (e) {
      const why = e instanceof Error ? e.message : String(e);
      // While the card is open it says so itself.
      if (!giving && at === files) problem = W.tree.notGiven(nameOf(file.path), to.name, why);
      return why;
    }
  }

  async function answered() {
    deleting = giving = leaving = null;
    await tick();
    list.focus();
    const at = lines.findIndex((l) => l.path === tree.selected);
    if (at >= 0) show(at);
  }

  function typed(e: Event & { currentTarget: HTMLInputElement }) {
    if (!naming) return;
    problem = null;
    const input = e.currentTarget;
    const { value } = input;
    naming.name = oneEnding(value, input.selectionStart ?? value.length, naming.ending);
    if (naming.name === value) return;
    input.value = naming.name;
    input.setSelectionRange(naming.name.length, naming.name.length);
  }

  /** On a row or on the empty place under them: what is made goes there. */
  function rightButton(e: MouseEvent) {
    e.preventDefault();
    if (byKey) return void (byKey = false);
    const row = (e.target as Element).closest<HTMLElement>("[data-path]");
    tree.selected = row?.dataset.path ?? null;
    openMenu(e.clientX, e.clientY);
  }

  /** It opens at once. Whether the file would run is told a little later, and the Rust side has the
   * last word also when he was quicker. */
  function openMenu(x: number, y: number) {
    const now = { of: "row", x, y } as const;
    menu = now;
    const mine = menu;
    known = null;
    const line = lines.find((l) => l.path === tree.selected);
    if (!line?.row || line.row.broken || line.row.kind === "folder") return;
    void howOpens(files.root, line.path).then((what) => menu === mine && (known = what));
  }

  function more(e: MouseEvent & { currentTarget: HTMLElement }) {
    const { left, bottom } = e.currentTarget.getBoundingClientRect();
    menu = { of: "tools", x: left, y: bottom + 2 };
  }

  const items = $derived.by(() => {
    const line = lines.find((l) => l.path === tree.selected);
    const rename = { id: "rename", words: W.tree.rename, key: inForce.keys.shown("tree.rename"), off: !line?.row || line.row.broken || stays(line) };
    const remove = { id: "delete", words: W.tree.delete, key: inForce.keys.shown("tree.delete"), off: rename.off };
    const folder = { id: "folder", words: W.tree.newFolder };
    const toGive = give && sessions.length && line?.row?.kind === "file" && !line.row.broken && canBeGiven(line.path);
    if (menu?.of === "row")
      return [...choices(line?.row ?? null, known), ...(toGive ? [{ id: "give", words: W.tree.give }] : []), { id: "file", words: W.tree.newFile }, folder, rename, remove];
    return [folder, rename, remove, { id: "refresh", words: W.tree.readAgain }, { id: "inside", words: W.tree.search, key: inForce.keys.shown("files.inside") }];
  });

  function pick(id: string) {
    menu = null;
    if (id === "refresh") void tree.refresh();
    else if (id === "inside") files.inside.open = true;
    else if (id === "delete") ask();
    else if (id === "outside") {
      leaving = files.docs.unsaved.find((d) => d.path === tree.selected) ?? null;
      if (!leaving) void outside(openFile);
    } else if (id === "show") void outside(showInFolder);
    else if (id === "open-folder") void outside(openFolder);
    else if (id === "copy-path") void copyPath();
    else if (id === "give") [giving, given, problem, naming] = [fileOf(tree.selected!), null, null, null];
    else void begin(id as "file" | "folder" | "rename");
  }

  /** Gives it to Windows. What did not go is said here, above the rows. */
  async function outside(way: typeof openFile, path = tree.selected ?? "") {
    const at = files;
    given = problem = naming = null;
    try {
      await way(at.root, path);
    } catch (e) {
      if (at === files) problem = notDone(path, explain(e));
    }
  }

  async function copyPath() {
    const [at, path] = [files, tree.selected ?? ""];
    given = problem = naming = null;
    try {
      const whole = await wholePath(at.root, path);
      await navigator.clipboard.writeText(whole).catch(() => Promise.reject(new Error(W.tree.notCopied)));
      if (at === files) given = copied(path);
    } catch (e) {
      if (at === files) problem = notDone(path, e instanceof Error ? e.message : explain(e));
    }
  }

  async function name(e: SubmitEvent) {
    e.preventDefault();
    if (!naming || refused || making) return;
    const { what, name, at } = naming;
    const may = fromHere();
    making = true;
    const done = await attempt(async () => {
      if (what === "rename") {
        files.docs.moved(at, await tree.rename(at, name));
      } else {
        const path = await tree.create(what, at, name);
        if (what === "file") await files.docs.open(path);
      }
    });
    making = false;
    if (!done) return;
    naming = null;
    await tick();
    // A new file has the keyboard in its text.
    if (what !== "file" && may()) list.focus();
    show(lines.findIndex((l) => l.path === tree.selected));
  }

  function leave() {
    naming = problem = null;
    list.focus();
  }

  /** The words for a button, or for the form. */
  function title(what: "file" | "folder" | "rename", at: string) {
    if (what === "rename") return W.tree.newName(nameOf(at));
    if (!at) return what === "file" ? W.tree.newFileHere : W.tree.newFolderHere;
    return what === "file" ? W.tree.newFileIn(nameOf(at)) : W.tree.newFolderIn(nameOf(at));
  }

  /** A question stands over the page. It cannot hold a key back from here: this listener is on the window too, and was there first. */
  const boxed = () => document.querySelector("dialog[open]") !== null;
  /** As in the editor, before the text sees the key. */
  function windowKeys(e: KeyboardEvent) {
    if (e.defaultPrevented || inForce.find(e) !== "files.inside") return;
    e.preventDefault();
    if (boxed()) return;
    files.inside.open = true;
    document.querySelector<HTMLInputElement>("[data-inside]")?.select();
  }
  const id = (path: string) => `desk-files-${files.root}-${path}`;
</script>

<svelte:window onkeydowncapture={windowKeys} />

<div class="tree">
  {#if files.inside.open}<SearchInside {files} />{/if}
  <div class="tools">
    <button data-control="sign" data-do="file" aria-label={W.tree.newFile} title={title("file", tree.target)} onclick={() => begin("file")}
      ><Sign name="new-file" /></button
    >
    <button data-control="sign" data-do="folder" aria-label={W.tree.newFolder} title={title("folder", tree.target)} onclick={() => begin("folder")}
      ><Sign name="new-folder" /></button
    >
    <button data-control="quiet" data-do="rename" title={inForce.keys.title("tree.rename", W.tree.renameTitle)} disabled={!tree.selected} onclick={() => begin("rename")}
      >{W.tree.rename}</button
    >
    <button class="more" data-control="sign" data-do="more" aria-haspopup="menu" aria-label={W.tree.more} title={W.tree.more} onclick={more}
      ><Sign name="menu" /></button
    >
    <button data-control="sign" data-do="refresh" aria-label={W.tree.readAgain} title={W.tree.readAgainTitle} onclick={() => tree.refresh()}
      ><Sign name="again" /></button
    >
    <button data-control="sign" data-do="inside" aria-label={W.tree.search} title={inForce.keys.title("files.inside", W.tree.searchTitle)} onclick={() => (files.inside.open = true)}
      ><Sign name="search" /></button
    >
  </div>
  {#if naming}
    <form onsubmit={name}>
      <label for="desk-files-name">{title(naming.what, naming.at)}</label>
      <input
        id="desk-files-name"
        autocomplete="off"
        spellcheck="false"
        required
        value={naming.name}
        oninput={typed}
        aria-invalid={!!refused}
        aria-describedby={refused ? "desk-files-refused" : undefined}
        onkeydown={(e) => e.key === "Escape" && leave()}
      />
      {#if refused}<p class="bad" id="desk-files-refused" role="alert">{refused}</p>{/if}
      <button data-control="main" disabled={!!refused || making}>{naming.what === "rename" ? W.tree.rename : W.tree.create}</button>
      <button type="button" data-control="quiet" onclick={leave}>{W.tree.cancel}</button>
    </form>
  {/if}
  {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
  {#if given}<p class="given" role="status">{given}</p>{/if}
  <div
    class="list"
    role="tree"
    tabindex="0"
    aria-label={W.tree.list}
    aria-activedescendant={tree.selected ? id(tree.selected) : undefined}
    bind:this={list}
    bind:clientHeight={height}
    onscroll={scrolled}
    onkeydown={keys}
    onpointerdown={() => (byKey = false)}
    oncontextmenu={rightButton}
  >
    <div class="all" style:height={`${lines.length * ROW}px`}>
      {#each shown as { line, open, y, indent } (line.path)}
        {#if line.row}
          <!-- The keys are handled by the tree, which keeps the focus. -->
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <div
            class={["row", line.row.kind, { chosen: tree.selected === line.path }]}
            id={id(line.path)}
            data-path={line.path}
            role="treeitem"
            tabindex="-1"
            aria-level={line.depth + 1}
            aria-selected={tree.selected === line.path}
            aria-expanded={open}
            title={line.row.kind === "file" ? `${line.row.name}, ${size(line.row.size)}` : line.row.name}
            style:transform={y}
            style:padding-left={indent}
            onclick={() => use(line)}
          >
            <span class="mark" aria-hidden="true">{open === undefined ? (line.row.kind === "link" ? "↗" : "") : open ? "▾" : "▸"}</span>
            <span class="name">{line.row.name}</span>
            {#if line.row.kind === "link"}<span class="soft">{W.tree.link}</span>{/if}
          </div>
        {:else}
          <div class="row soft" title={line.note} style:transform={y} style:padding-left={indent}>
            <span class="mark"></span><span class="name">{line.note}</span>
          </div>
        {/if}
      {/each}
    </div>
  </div>
</div>
{#if menu}<Menu {items} x={menu.x} y={menu.y} label={W.tree.menu} {pick} close={() => (menu = null)} />{/if}
{#if deleting}<Delete {files} {...deleting} close={answered} />{/if}
{#if leaving}<OpenUnsaved docs={files.docs} doc={leaving} open={(path) => void outside(openFile, path)} close={answered} />{/if}
{#if giving}<GiveFile {files} {sessions} file={giving} {hand} close={answered} />{/if}

<style>
  .tree {
    position: relative;
    height: 100%;
    min-height: 0;
    display: flex;
    flex-direction: column;
    background: var(--side, var(--card));
    color: var(--on-side, inherit);
    container-type: inline-size;
  }
  .tools {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
    padding: 4px 6px;
    --control-ink: var(--soft);
    --control-edge: transparent;
    border-bottom: 1px solid var(--side-line, var(--line));
  }
  .more {
    display: none;
  }
  /* Where the room is short the controls of a look that has them larger stand closer, so that the last
     one does not fall on a row of its own. */
  @container (max-width: 270px) {
    .tools {
      gap: var(--f-files-tree-gap, var(--control-space));
      padding: var(--f-files-tree-pad, 4px 6px);
    }
  }
  /* In the smallest window the tools stay in one line: the signs, and the words in the menu,
     which has all of them. What is named here is not in sight above the tree. */
  @container (max-width: 240px) {
    .tools {
      flex-wrap: nowrap;
    }
    .tools [data-do="rename"] {
      display: none;
    }
    .more {
      display: inline-flex;
    }
  }
  form {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
    padding: 8px 10px;
    border-bottom: 1px solid var(--side-line, var(--line));
    background: var(--page);
  }
  label,
  input {
    width: 100%;
    font-size: 13px;
  }
  input {
    padding: 4px 8px;
    border: 1px solid var(--field-line, var(--line));
    border-radius: 6px;
    color: var(--on-field, var(--text));
    background: var(--field, var(--card));
  }
  .bad {
    margin: 0;
    padding: 6px 10px;
    font-size: 13px;
    color: var(--bad);
  }
  .given {
    margin: 0;
    padding: 6px 10px;
    font-size: 13px;
    color: var(--soft);
  }
  form .bad {
    width: 100%;
    padding: 0 2px;
  }
  .list {
    flex: 1;
    min-height: 0;
    overflow: auto;
    outline-offset: -2px;
  }
  .all {
    position: relative;
    overflow: hidden;
  }
  .row {
    position: absolute;
    inset: 0 0 auto;
    height: 26px;
    display: flex;
    align-items: center;
    gap: 4px;
    padding-right: 8px;
    font-size: 14px;
    white-space: nowrap;
    cursor: pointer;
    user-select: none;
  }
  .row:hover {
    background: var(--hover, color-mix(in srgb, var(--chosen) 50%, transparent));
  }
  .row.chosen {
    background: var(--chosen);
    color: var(--on-chosen, inherit);
  }
  .mark {
    flex: none;
    width: 16px;
    text-align: center;
    color: var(--soft);
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .soft {
    color: var(--soft);
    font-size: 12px;
    cursor: default;
  }
  /* The tree has the keyboard: on this ground every text takes the one colour. */
  .list:focus .row.chosen {
    color: var(--on-chosen-focus, inherit);
    background: var(--chosen-focus, var(--chosen));
  }
  .list:focus .row.chosen :is(.mark, .soft) {
    color: var(--on-chosen-focus, var(--soft));
  }
</style>
