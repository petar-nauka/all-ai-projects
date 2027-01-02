<!-- The line for writing, with the files, the pictures and the menus above it. While a turn goes
  on, the stop stands in the place of „Изпрати“, and what is written is added to that turn,
  or waits for its end when the maker has a queue. What
  only one program has, such as its models, comes from its panel in the snippets. -->
<script lang="ts" module>
  import type { Snippet } from "svelte";

  /** For what the panel of a program puts here: which of its menus is open, and what it can do. */
  export type Menu = {
    readonly is: string | null;
    /** Opens this one, and closes it when it is the open one. */
    open: (what: string) => void;
    /** With `back` the keyboard goes back to the line. */
    close: (back?: boolean) => void;
    /** Asks Windows for pictures. */
    pick: () => void;
    /** The largest height of the line, in pixels. */
    readonly most: number;
  };
  /** For a turn that takes no message at all: what the empty line says, and why nothing is added. `never`: no turn
   * of this program takes one, so the button is not called one for adding. */
  export type Deaf = { line: string; add?: string; never?: boolean };
  /** A row of the list at `/`. Its name is that of no other row. `mark` is a warning in a word or two. */
  export type Row = { name: string; about: string; hint?: string; mark?: string };
  /** A list of the panel that is open while only a `/` with letters stands in the line. The keys, and
   * what is said of it to a program that reads the screen, are here. */
  export type Slash = {
    label: string;
    /** The rows for these letters, in their order. null: there is no list now. */
    rows: (letters: string) => readonly Row[] | null;
    /** The words when no row has these letters. */
    none: string;
    /** What stands in the line after a choice, with the caret at its end. Nothing is sent. */
    chosen: (row: Row) => string;
  };
  /** What the panel of a program adds to the line. */
  export type Parts = {
    /** What is in the open menu. */
    menus?: Snippet<[Menu]>;
    /** The buttons before the rules. A button that opens a menu has `aria-haspopup`. */
    choices?: Snippet<[Menu]>;
    /** Who approves and what protects the files, in one line with the class `rules`. A button in it can
     * open a menu. */
    rules?: Snippet<[Menu]>;
    /** Between the line and its buttons. */
    warns?: Snippet;
    /** Under the buttons. */
    below?: Snippet<[Menu]>;
    deaf?: Deaf;
    /** The window lets nothing start here now. */
    reads?: boolean;
    slash?: Slash;
    /** What the program gets of so many files that are named in the line, in a sentence. Without it only
     * their paths are shown. */
    gets?: (files: number) => string;
    /** Another maker whose model answers here, by its name: said where a text of before is given to it. */
    service?: string | null;
    /** What is to be said of a file that the text names with `@`, before it is sent. */
    warnsOf?: (path: string) => string | null;
  };
</script>

<script lang="ts" generics="T extends Top, Own extends Kind">
  import { tick } from "svelte";
  import { talkKeys } from "./keys.svelte";
  import Above from "./Above.svelte";
  import { after, again, endOf, named, outside, slashed, sought, withName, type Name } from "./names";
  import PictureView from "./PictureView.svelte";
  import Queued from "./Queued.svelte";
  import { placed, quoted } from "./quote";
  import { sizeOf } from "./pictures";
  import Sign, { type Signs } from "./Sign.svelte";
  import type { Attached, Talk } from "./talk.svelte";
  import type { Found, Kind, Top } from "./view";
  import { W } from "./words";

  type Given = {
    talk: Talk<T, Own>;
    /** The program, as the person calls it. */
    who: string;
    most: number;
    sign?: Signs;
    /** The place is for a request that waits. */
    tight: boolean;
    /** A file is held over the panel and can be dropped. */
    held: boolean;
    /** How much of the panel this takes. */
    space?: number;
  } & Parts;
  let { talk, who, most, menus, choices, rules, warns, below, deaf, reads = false, slash, gets, service, warnsOf, sign, tight, held, space = $bindable(0) }: Given = $props();

  let menu = $state<string | null>(null);
  let line: HTMLTextAreaElement;
  let row: HTMLElement;
  let file: HTMLInputElement;
  const id = $props.id();

  /** After a choice the keyboard is again where one types. */
  export const focus = () => line.focus();

  /** Puts a passage in as a quotation, where the caret stands. What is typed stays, also what is
   * selected there, and nothing is sent. */
  export function quote(passage: string) {
    if (hunt) shut();
    focus();
    // Never inside the name of a file, which goes whole.
    const at = outside(line.selectionEnd, was, draft.files);
    put(at, at, placed(draft.text, at, quoted(passage)));
  }

  const top = $derived(talk.top);
  /** Nothing that the program does now can take a message. */
  const busy = $derived(!!top?.turn && !talk.takesMore);
  /** Below this the line beside „Спри хода“ is for the rules, and the empty line says what is done. */
  const NARROW = 560;
  const adds = $derived(W.write.adds(who));

  // ---- Files by `@` ----
  const MOST_SHOWN = 50;
  const draft = $derived(talk.draft);
  /** The `@` before the caret with its letters, while the list is open. */
  let hunt = $state.raw<{ at: number; letters: string } | null>(null);
  let chosen = $state(0);
  /** The `@` for which the list was closed with Esc. */
  let closed: number | null = null;
  /** All that were chosen in this line, for an undo. */
  let known: Name[] = [];
  let was = 0;
  /** What the page heard before a change of the text: where it begins, and what kind it is. */
  let begins: number | undefined;
  let undo = false;
  let [wide, tall, scrolled] = $state([0, 0, 0]);

  /** For the letters that are typed now; an answer for older ones is not chosen from. */
  const files = $derived.by((): Found[] | null => {
    const got = talk.hunt;
    return hunt?.letters && got && got.letters === hunt.letters && "files" in got ? got.files.slice(0, MOST_SHOWN) : null;
  });
  /** One row: the line and the stop. What is attached is never out of sight. */
  const brief = $derived(tight && !draft.pictures.length && !draft.files.length && !menu && !top?.queued);
  const ofNamed = $derived(warnsOf ? named(draft.text, draft.files).flatMap((path) => warnsOf(path) ?? []) : []);
  const paths = $derived([...new Set(draft.files.map((one) => one.whole))]);
  /** The text cut at the names, to mark them. */
  const pieces = $derived.by(() => {
    const all: { text: string; name: boolean }[] = [];
    let from = 0;
    for (const one of draft.files) {
      all.push({ text: draft.text.slice(from, one.at), name: false }, { text: draft.text.slice(one.at, endOf(one)), name: true });
      from = endOf(one);
    }
    return [...all, { text: draft.text.slice(from) + "\u200b", name: false }];
  });

  /** Is the caret behind an `@` with letters? */
  function look() {
    const { selectionStart: at, selectionEnd: end } = line;
    const now = at === end && document.activeElement === line ? sought(draft.text, at, draft.files) : null;
    if (now?.at !== closed) closed = null;
    if (!now || closed !== null) return void (hunt && shut());
    if (hunt?.at === now.at && hunt.letters === now.letters) return;
    hunt = now;
    chosen = 0;
    talk.seek(now.letters);
  }

  function shut() {
    hunt = null;
    talk.noSeek();
  }

  /** Changes the text as the keyboard would, so that Ctrl+Z takes it back. */
  function put(from: number, to: number, text: string) {
    line.setSelectionRange(from, to);
    if (document.execCommand(text ? "insertText" : "delete", false, text)) return;
    line.setRangeText(text, from, to, "end");
    typed();
  }

  /** A name goes whole. */
  function before(e: InputEvent) {
    const { selectionStart: from, selectionEnd: to } = line;
    undo = e.inputType.startsWith("history");
    begins = e.inputType.startsWith("insert") ? from : undefined;
    if (e.isComposing || from !== to || !/^deleteContent(Backward|Forward)$/.test(e.inputType)) return;
    const back = e.inputType === "deleteContentBackward";
    const one = draft.files.find((n) => (back ? endOf(n) : n.at) === from);
    if (!one) return;
    e.preventDefault();
    begins = undefined;
    put(one.at, endOf(one), "");
  }

  function typed() {
    const { names, rests } = after(draft.text, line.value, line.selectionStart, draft.files, begins);
    const back = undo;
    [begins, undo] = [undefined, false];
    draft.text = line.value;
    draft.files = back ? again(line.value, names, known) : names;
    if (!back) for (const [from, to] of rests) put(from, to, "");
    talk.notAdded = "";
    passed = false;
    if (slashed(draft.text) === null) moved = "";
    look();
  }

  /** The caret does not stand inside a name. */
  function moves() {
    if (document.activeElement !== line) return;
    const { selectionStart: from, selectionEnd: to, selectionDirection: way } = line;
    const [fixed, caret] = way === "backward" ? [to, from] : [from, to];
    const now = outside(caret, was, draft.files);
    const inside = from === to ? undefined : draft.files.find((n) => n.at < fixed && fixed < endOf(n));
    const held = from === to ? now : inside ? (now > fixed ? inside.at : endOf(inside)) : fixed;
    was = now;
    if (now !== caret || held !== fixed) line.setSelectionRange(Math.min(held, now), Math.max(held, now), held > now ? "backward" : "forward");
    look();
  }

  function pick(file: Found) {
    if (!hunt) return;
    const { at, letters } = hunt;
    const twice = (one: { name: string; whole: string }) => one.name === file.name && one.whole !== file.whole;
    // Two files of one name are told apart by their folders.
    const name = files?.some(twice) || draft.files.some(twice) ? file.path : file.name;
    const to = at + 1 + letters.length;
    const room = /^\s/.test(draft.text.slice(to)) ? "" : " ";
    shut();
    put(at, to, `@${name}${room}`);
    const one: Name = { at, name, path: file.path, whole: file.whole };
    known = [...known.filter((n) => n.name !== name), one];
    draft.files = again(draft.text, draft.files, [one]);
    was = line.selectionStart;
    focus();
  }

  /** A file that the window gives, from where the caret stands. The keyboard stays where it is. */
  function name(file: Found) {
    if (hunt) shut();
    const at = outside(line.selectionEnd, was, draft.files);
    const { text, names, caret, one } = withName(draft.text, draft.files, at, file);
    known = [...known.filter((n) => n.name !== one.name), one];
    [draft.text, draft.files, talk.notAdded] = [text, names, ""];
    was = caret;
    void tick().then(() => line.setSelectionRange(caret, caret));
  }
  $effect(() => {
    const now = talk;
    now.name = name;
    return () => void (now.name = null);
  });

  /** The keys of the list while it is open. Whether the key was for it. */
  function hunts(e: KeyboardEvent): boolean {
    if (!hunt || e.isComposing) return false;
    if (e.key === "Escape") {
      closed = hunt.at;
      shut();
      return true;
    }
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    // Rows of older letters may stand there for a moment: the arrow is still for the list.
    if (step && hunt.letters && talk.hunt?.letters !== hunt.letters) return true;
    if (step && files?.length) {
      chosen = (chosen + step + files.length) % files.length;
      void tick().then(() => row.querySelector("[data-file][aria-selected=true]")?.scrollIntoView({ block: "nearest" }));
      return true;
    }
    if ((e.key !== "Enter" && e.key !== "Tab") || e.shiftKey) return false;
    const file = files?.[chosen];
    if (file) pick(file);
    // Its answer is on the way: Enter must not send the letters in place of the file.
    return !!file || (!!hunt?.letters && talk.hunt?.letters !== hunt.letters);
  }

  // ---- The list of the panel at `/` ----
  /** The keyboard is in the line. */
  let typing = $state(false);
  /** Closed with Esc or by a choice, until the next letter. */
  let passed = $state(false);
  /** The row to which the arrows went, by its name: more letters do not move it to another one. */
  let moved = $state("");
  const begun = $derived(typing && !passed && !menu && !hunt ? slashed(draft.text) : null);
  const offered = $derived(begun === null ? null : (slash?.rows(begun) ?? null));
  const pointed = $derived(Math.max(0, offered?.findIndex((one) => one.name === moved) ?? 0));

  /** Said whole: from the row itself Edge makes one word of the name and the mark, with a blank between them on the page. */
  const heardAs = (one: Row) => [`/${one.name}`, one.hint, one.mark, one.about].filter(Boolean).join(" ");

  function choose(one: Row) {
    put(0, draft.text.length, slash!.chosen(one));
    [passed, moved] = [true, ""];
    focus();
  }

  /** As `hunts`, for this list. */
  function offers(e: KeyboardEvent): boolean {
    if (!offered || e.isComposing || e.ctrlKey || e.altKey || e.metaKey) return false;
    if (e.key === "Escape") {
      [passed, moved] = [true, ""];
      return true;
    }
    const one = offered[pointed];
    if (!one) return false;
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (step) {
      moved = offered[(pointed + step + offered.length) % offered.length]!.name;
      void tick().then(() => row.querySelector("[data-slash][aria-selected=true]")?.scrollIntoView({ block: "nearest" }));
      return true;
    }
    if ((e.key !== "Enter" && e.key !== "Tab") || e.shiftKey) return false;
    // A name that is written whole is sent, as any other text, unless the arrows went to a row.
    if (e.key === "Enter" && one.name !== moved && offered.some(({ name }) => name === begun)) return false;
    choose(one);
    return true;
  }

  const its: Menu = {
    get is() {
      return menu;
    },
    open(what) {
      if (menu === what) return close();
      menu = what;
    },
    close: (back = true) => close(back),
    pick: () => file.click(),
    get most() {
      return most;
    },
  };

  /** The keyboard goes into the menu, also when its list comes a moment later. */
  $effect(() => {
    void talk.lists;
    if (!menu) return;
    const here = () => row.querySelector<HTMLElement>(".menu");
    void tick().then(() => {
      const at = here();
      if (at !== document.activeElement && at?.contains(document.activeElement)) return;
      // One with only words has it itself, so that Esc closes it.
      const first = at?.querySelector<HTMLElement>("[data-first]") ?? at?.querySelector<HTMLElement>("[aria-checked=true], button:not(:disabled)");
      (first ?? at)?.focus();
    });
  });

  function close(back = true) {
    menu = null;
    if (back) focus();
  }

  function send(e: KeyboardEvent) {
    if (hunts(e) || offers(e)) {
      e.preventDefault();
      return e.stopPropagation();
    }
    const command = talkKeys.find(e);
    const queues = talk.queues && !!top?.turn;
    if (command === "talk.queue" && queues && !e.isComposing) {
      e.preventDefault();
      return talk.queue();
    }
    // The key of another command, which hears it later.
    if (command && command !== "talk.queue") return;
    if (e.key !== "Enter" || e.shiftKey || e.isComposing) return;
    e.preventDefault();
    // It was the key of the queue: nothing goes at once that was meant to wait.
    if (e.ctrlKey && queues) return;
    if (top?.turn) talk.add();
    else talk.say();
  }

  function inMenu(e: KeyboardEvent) {
    if (!menu) return;
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      return close();
    }
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    const all = [...row.querySelectorAll<HTMLElement>(".menu input, .menu button:not(:disabled)")];
    if (!step || !all.length) return;
    e.preventDefault();
    const at = all.indexOf(document.activeElement as HTMLElement);
    all[(at + step + all.length) % all.length]?.focus();
  }

  function pasted(e: ClipboardEvent) {
    const data = e.clipboardData;
    const files = [...(data?.files ?? [])];
    // Many programs give a picture of a text beside the text itself.
    if (!files.length || data?.getData("text/plain")) return;
    e.preventDefault();
    talk.attach(files, true);
  }

  function picked() {
    talk.attach(file.files ?? []);
    file.value = "";
    focus();
  }

  const remove = (picture: Attached) => {
    talk.detach(picture);
    focus();
  };

  /** The picture that is shown large. */
  let large = $state.raw<Attached | null>(null);
  const discard = () => {
    const one = large;
    large = null;
    if (one) talk.detach(one);
    // The page takes no keyboard until the larger view is gone from it.
    void tick().then(focus);
  };
</script>

<svelte:window onpointerdown={(e) => menu && !(e.target as Element).closest(".menu, [aria-haspopup]") && close(false)} />

<svelte:document onselectionchange={moves} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class={["write", { brief }]} bind:this={row} bind:offsetHeight={space} onkeydown={inMenu} style:--most="{Math.max(60, most)}px">
  {#if menu}
    <div class="menu" data-menu={menu} tabindex="-1">
      {@render menus?.(its)}
    </div>
  {:else if hunt}
    <!-- The keyboard stays in the line, also after a press here. -->
    <div class="menu" data-menu="files" data-letters={talk.hunt?.letters} id="{id}-files" role="listbox" tabindex="-1" aria-label={W.files.list} onmousedown={(e) => e.preventDefault()}>
      {#if !hunt.letters}
        <p class="soft">{W.files.type}</p>
      {:else if talk.hunt && "why" in talk.hunt}
        <p class="warn" data-is="no-search">{W.files.noSearch(talk.hunt.why)}</p>
      {:else if !talk.hunt}
        <p class="soft" role="status">{W.files.busy}</p>
      {:else}
        {#each talk.hunt.files.slice(0, MOST_SHOWN) as one, n (one.whole)}
          <button
            class="one"
            data-row
            role="option"
            tabindex="-1"
            id="{id}-file-{n}"
            data-file={one.path}
            aria-selected={n === chosen}
            title={one.whole}
            onclick={() => files?.[n] === one && pick(one)}
          >
            <b>{one.name}</b>
            <small>{one.path}</small>
          </button>
        {:else}
          <p data-is="no-files">{W.files.none}</p>
        {/each}
        {#if talk.hunt.more}
          <p class="soft" data-is="more-files">{W.files.more}</p>
        {/if}
      {/if}
    </div>
  {:else if offered}
    <div class="menu" data-menu="slash" id="{id}-slash" role="listbox" tabindex="-1" aria-label={slash?.label} onmousedown={(e) => e.preventDefault()}>
      {#each offered as one, n (n)}
        <button class="one" data-row role="option" tabindex="-1" id="{id}-slash-{n}" data-slash={one.name} aria-label={heardAs(one)} aria-selected={n === pointed} onclick={() => choose(one)}>
          <b>/{one.name}</b>
          {#if one.hint}<span class="soft">{one.hint}</span>{/if}
          {#if one.mark}<span class="warn">{one.mark}</span>{/if}
          <small>{one.about}</small>
        </button>
      {:else}
        <p class="soft">{slash?.none}</p>
      {/each}
    </div>
  {/if}

  {#if talk.queues}<Queued {talk} {who} then={focus} />{/if}

  {#if talk.draft.pictures.length}
    <ul class="pictures" aria-label={W.write.pictures}>
      {#each talk.draft.pictures as one (one.shown)}
        <li>
          <button class="small" data-row data-do="enlarge" aria-label={W.write.enlarge(one.name)} title={W.write.enlargeHint} onclick={() => (large = one)}><img src={one.shown} alt="" /></button>
          <span class="called"><span>{one.name}</span> <small>{one.width} × {one.height}, {sizeOf(one.bytes)}</small></span>
          <button data-control="sign" data-do="detach" aria-label={W.write.detach(one.name)} title={W.write.detachHint} onclick={() => remove(one)}><Sign name="close" {sign} words="✕" /></button>
        </li>
      {/each}
    </ul>
    {#if talk.blind}<p class="warn" data-is="blind">{talk.blind}</p>{/if}
  {/if}

  {#if talk.refused.length}
    <div class="warn" data-is="refused" role="alert">{#each talk.refused as why, n (n)}<p>{why}</p>{/each}</div>
  {/if}
  {#if large}<PictureView picture={large} close={() => (large = null)} remove={discard} />{/if}

  {#if held}<p class="held" data-is="held">{W.write.drop}</p>{/if}

  {#if ofNamed.length}<div class="warn" data-is="named" role="status">{#each ofNamed as said, n (n)}<p>{said}</p>{/each}</div>{/if}

  <Above {talk} {who} {service} />

  <!-- A look can draw the line and what is chosen under it as one field. -->
  <div class="box">
    <div class="field">
      <textarea
        bind:this={line}
        bind:clientWidth={wide}
        bind:clientHeight={tall}
        value={draft.text}
        onbeforeinput={before}
        oninput={typed}
        onkeydown={send}
        onpaste={pasted}
        onfocus={() => { typing = true; look(); }}
        onblur={() => { typing = false; shut(); }}
        onscroll={() => (scrolled = line.scrollTop)}
        rows="1"
        aria-label={W.write.to(who)}
        aria-autocomplete="list"
        aria-controls={hunt ? `${id}-files` : offered ? `${id}-slash` : undefined}
        aria-activedescendant={files?.length ? `${id}-file-${chosen}` : offered?.length ? `${id}-slash-${pointed}` : undefined}
        placeholder={reads
          ? W.write.reads
          : top?.rests
          ? (top.rests === "returns" ? W.write.afterGoOn : W.write.afterBegin)
          : deaf
            ? deaf.line
            : top?.turn && brief
              ? talk.takesQueued
                ? W.write.addOrQueue
                : W.write.addToWork
              : top?.turn
                ? W.write.works(who)
                : (wide < NARROW ? W.write.narrow(who) : W.write.wide(who))}
      ></textarea>
      {#if draft.files.length}
        <div class="marks" aria-hidden="true" style:width="{wide}px" style:height="{tall}px">
          <div style:transform="translateY({-scrolled}px)">{#each pieces as piece, n (n)}{#if piece.name}<mark>{piece.text}</mark>{:else}{piece.text}{/if}{/each}</div>
        </div>
      {/if}
    </div>
    {#if paths.length}
      <div class="named" data-is="files">
        {#if gets}<p class="soft">{gets(paths.length)}</p>{/if}
        <ul>{#each paths as path (path)}<li><code>{path}</code></li>{/each}</ul>
      </div>
    {/if}
    {#if talk.notAdded}<p class="warn" data-is="why-not-added" role="alert">{talk.notAdded}</p>{/if}
    <input class="file" bind:this={file} type="file" accept="image/png,image/jpeg,image/gif,image/webp" multiple tabindex="-1" aria-hidden="true" onchange={picked} />

    {@render warns?.()}

    <div class="row">
      {@render choices?.(its)}
      {@render rules?.(its)}
      {#if top?.turn}
        <div class="now">
          <button data-control="main" data-do="add" disabled={!talk.canAdd} title={deaf?.add ?? (busy ? W.write.busy(who) : adds)} onclick={() => { talk.add(); focus(); }}>{deaf?.never ? W.write.send : talk.queues ? W.write.addNow : wide < NARROW ? W.write.add : W.write.addToWork}</button>
          {#if talk.takesQueued}
            <button data-control="quiet" data-do="queue" disabled={!talk.canQueue} aria-keyshortcuts={talkKeys.aria("talk.queue")} title={W.write.queueHint(talkKeys.told("talk.queue"))} onclick={() => { talk.queue(); focus(); }}>{W.write.queue}</button>
          {/if}
          <button data-control="quiet" data-do="stop" disabled={top.turn === "stops"} title={W.write.stopHint(who)} onclick={() => { talk.stop(); focus(); }}>{W.write.stop}</button>
        </div>
      {:else}
        <button data-control="main" data-do="say" disabled={!talk.canSay} onclick={() => { talk.say(); focus(); }}>{W.write.send}</button>
      {/if}
    </div>
  </div>
  {@render below?.(its)}
</div>

<style>
  .write {
    position: sticky;
    z-index: 2;
    bottom: 0;
    background: inherit;
    display: flex;
    flex-direction: column;
    flex-shrink: 0;
    gap: 6px;
    /* Over the line of the card above it, where the look draws one there. */
    margin-top: var(--f-talk-write-over, 0);
    padding: var(--f-talk-write-space, 8px 12px 10px);
    border-top: var(--f-talk-write-line, 1px solid var(--l));
  }

  /* What stands above the field and under it. */
  .write > :global(:is(.queue, .above, .pictures, [data-is="blind"], [data-is="refused"])) {
    padding: var(--f-talk-write-above, 0);
  }

  .write > .box ~ :global(*) {
    padding: var(--f-talk-write-below, 0);
  }

  .box {
    display: var(--f-talk-box, contents);
    flex-direction: column;
    gap: 6px;
    min-width: 0;
    padding: var(--f-talk-box-pad, 0);
    border: var(--f-talk-box-line, 0 none);
    border-bottom: var(--f-talk-box-under, var(--f-talk-box-line, 0 none));
    border-radius: var(--f-talk-box-corner, 0);
    corner-shape: var(--f-talk-curve, round);
    background: var(--f-talk-box-ground, none);
  }

  /* The keyboard is in the line: the look shows it on the whole field. */
  .box:has(textarea:focus-visible) {
    border-color: var(--focus, var(--l));
    box-shadow: var(--f-talk-box-ring, none);
  }

  textarea,
  .menu :global(input[type="text"]) {
    box-sizing: border-box;
    width: 100%;
    padding: 6px 10px;
    border: 1px solid var(--field-line, var(--l));
    border-radius: var(--f-talk-small-corner, 6px);
    background: var(--field, none);
    color: var(--on-field, inherit);
    font: inherit;
  }

  .field {
    position: relative;
    display: flex;
  }

  textarea {
    field-sizing: content;
    min-height: var(--f-talk-text-low, 0);
    max-height: var(--most);
    padding: var(--f-talk-text-pad, 6px 10px);
    /* Always as wide as this: the layer with the marks counts on it. */
    border-color: var(--f-talk-text-edge, var(--field-line, var(--l)));
    border-radius: var(--f-talk-text-corner, 6px);
    background: var(--f-talk-text-ground, var(--field, none));
    resize: none;
  }

  /* The ring of the window, and not two of them where the whole field has one. */
  textarea:focus-visible {
    outline-color: var(--f-talk-text-ring, var(--focus, var(--accent)));
  }

  /* The same letters in the same places, not seen: only the ground of a name shows. It lies over the
   * letters of the line too, so with more of it they are too faint: `colour.test.mjs`. */
  .marks {
    position: absolute;
    top: 1px;
    left: 1px;
    box-sizing: border-box;
    padding: var(--f-talk-text-pad, 6px 10px);
    overflow: hidden;
    color: transparent;
    font: inherit;
    white-space: pre-wrap;
    overflow-wrap: break-word;
    pointer-events: none;
  }

  .marks mark {
    border-radius: 4px;
    background: color-mix(in srgb, var(--accent, light-dark(#0b6b55, #83dcbd)) 24%, transparent);
    color: transparent;
  }

  .named {
    max-height: 90px;
    overflow-y: auto;
    font-size: 0.87em;
  }

  .named p {
    margin: 0;
  }

  .named ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  textarea::placeholder,
  .menu :global(input::placeholder) {
    color: var(--field-hint, light-dark(#6b6b6b, #a0a0a0));
  }

  .brief {
    flex-direction: row;
    align-items: flex-end;
    padding-block: 6px;

    .box {
      flex: 1;
      flex-direction: row;
      align-items: flex-end;
      padding-block: var(--f-talk-box-brief, 0);
    }

    textarea {
      min-height: 0;
    }

    .field {
      flex: 1;
      min-width: 0;
    }

    .row {
      flex-wrap: nowrap;
      align-self: center;
    }

    .row > :global(:not(.rules, .now, [data-do="say"])),
    [data-do="add"]:disabled,
    [data-do="queue"]:disabled {
      display: none;
    }

    :global(.rules:not(:has(.warn))) {
      display: none;
    }
  }

  .file {
    display: none;
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px var(--control-space, 4px);
    font-size: 0.93em;
  }

  .now,
  .row [data-do="say"] {
    margin-left: auto;
  }

  /* What one can do while a turn goes on stays together, with the stop at its end. */
  .now {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 4px var(--control-space, 4px);
  }

  /* It says what may be done, so it is never cut: it goes to a row of its own, and there to a second one, whole if it can. */
  .row :global(.rules) {
    flex: 1 1 auto;
    min-width: 0;
    margin-left: 6px;
    /* The ring of the keyboard on its button needs 3 pixels more. */
    overflow: clip;
    overflow-clip-margin: 3px;
    color: var(--s);
  }

  .row :global(.rules .whole) {
    display: inline-block;
    max-width: 100%;
    /* As high as the button, so that under it there is place for its ring. */
    line-height: 24px;
  }

  .row :global(.rules:not(.who) button) {
    flex-wrap: wrap;
    justify-content: flex-start;
    row-gap: 0;
    text-align: start;
    white-space: normal;
  }

  /* „Спри хода“ stands exactly where „Изпрати“ stood, also when the rules take two rows. */
  .now,
  .row [data-do="say"] {
    align-self: flex-end;
  }

  .row :global(button) {
    max-width: 100%;
  }

  .menu {
    position: absolute;
    z-index: 2;
    bottom: calc(100% - 4px);
    left: 12px;
    box-sizing: border-box;
    width: min(420px, calc(100% - 24px));
    max-height: calc(var(--most) * 1.5);
    padding: 8px;
    overflow-y: auto;
    border: 1px solid var(--float-line, var(--l));
    border-radius: var(--f-talk-menu-corner, 8px);
    corner-shape: var(--f-talk-curve, round);
    background: var(--float, var(--card, light-dark(#ffffff, #20242a)));
    box-shadow: var(--f-talk-menu-shadow, 0 4px 16px var(--shadow, rgb(0 0 0 / 0.25)));
  }

  .menu:focus {
    outline: none;
  }

  .menu :global(h3) {
    padding: 0 6px;
  }

  .menu :global(p) {
    padding: 0 6px;
  }

  /* A row of a list, and no control of the forms of the theme. */
  .menu :global(.one) {
    display: block;
    width: 100%;
    padding: 5px 8px;
    border: 1px solid transparent;
    border-radius: var(--f-talk-small-corner, 6px);
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .menu :global(.one:disabled) {
    opacity: 0.5;
    cursor: default;
  }

  .menu :global(.one[aria-selected="true"]),
  .menu :global(.one[aria-checked="true"]) {
    border-color: var(--accent, light-dark(#0b6b55, #83dcbd));
  }

  .menu :global(.one:focus-visible),
  .menu :global(.one:hover:not(:disabled)) {
    background: var(--hover, var(--page, light-dark(#f4f5f7, #17191d)));
  }

  .menu :global(.one small) {
    display: block;
    color: var(--s);
    overflow-wrap: anywhere;
  }

  .pictures {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    max-height: 120px;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  .pictures li {
    display: flex;
    align-items: center;
    gap: 6px;
    max-width: 100%;
    padding: 3px 4px;
    border: 1px solid var(--l);
    border-radius: var(--f-talk-small-corner, 6px);
    font-size: 0.87em;
  }

  /* Over the line and what stands around it; it moves nothing while the hand looks for its place. */
  .held {
    position: absolute;
    inset: 4px;
    z-index: 3;
    display: grid;
    place-content: center;
    margin: 0;
    padding: 4px 8px;
    border: 2px dashed var(--accent, light-dark(#2b5fc1, #8ab0ff));
    border-radius: var(--f-talk-menu-corner, 8px);
    background: var(--card, light-dark(#ffffff, #20242a));
    font-weight: 600;
    text-align: center;
    pointer-events: none;
  }

  .called {
    display: grid;
    min-width: 0;
  }

  .called small {
    color: var(--s);
    white-space: nowrap;
  }

  [data-is="refused"] p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .called span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .pictures img {
    width: 40px;
    height: 32px;
    object-fit: cover;
    border-radius: 3px;
  }

  .pictures .small {
    flex: none;
    padding: 0;
    border: 1px solid transparent;
    border-radius: 3px;
    background: none;
    line-height: 0;
    cursor: zoom-in;
  }
</style>
