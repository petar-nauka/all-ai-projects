<script lang="ts">
  import Sign, { type SignName } from "../../../theme/signs/Sign.svelte";
  import { programAndAccount, type Project } from "./desk";
  import { markWords } from "./marks";
  import { signOfProgram } from "./programs";
  import { room, type Tab } from "./room.svelte";
  import { W } from "./words";

  let { close }: { close: () => void } = $props();

  let typed = $state("");
  let at = $state(0);
  let list = $state<HTMLElement>();

  const plain = (s: string) => s.toLocaleLowerCase("bg");
  const all = room.groups.flatMap((g) => room.inGroup(g));
  /** What an open project has beside its sessions, and what is said of it. */
  const places = $derived([
    { place: "changes", called: W.quick.changes, about: W.quick.changesAbout },
    { place: "table", called: W.quick.table, about: W.quick.tableAbout },
  ] as const);
  /** A project, a tab of its row, which is a session that is not closed or a plain terminal, or
   * one of the places of an open project. */
  type Found = { key: string; project: Project; tab?: Tab; place?: "changes" | "table"; sign?: SignName; name: string; about: string };

  const found = $derived.by<Found[]>(() => {
    const words = plain(typed).split(/\s+/).filter(Boolean);
    // Found by its name before one whose folder alone has the words: a digit is in many paths.
    const named = (p: Project) => Number(words.every((w) => plain(`${p.name} ${p.group}`).includes(w)));
    const projects = all
      .filter((p) => words.every((w) => plain(`${p.name} ${p.group} ${p.folder}`).includes(w)))
      .sort((a, b) => named(b) - named(a))
      .map((project) => {
        const { id, name, group, folder } = project;
        return { key: `project-${id}`, project, name, about: `${group ? `${group} · ` : ""}${folder}` };
      });
    if (!words.length) return projects;
    // The name of a project alone finds the project and not all that is in it.
    const tabs = all.flatMap((project) =>
      room
        .tabsOf(project)
        .filter(({ name }) => words.every((w) => plain(`${name} ${project.name}`).includes(w)) && words.some((w) => plain(name).includes(w)))
        .map((tab) => {
          const s = tab.session;
          const about = s ? [project.name, programAndAccount(s, room.profileLabel(s.profile)), markWords(s.id)] : [project.name, "PowerShell"];
          return { key: tab.place, project, tab, sign: signOfProgram(s?.program ?? "PowerShell"), name: tab.name, about: about.filter(Boolean).join(" · ") };
        }),
    );
    // The project in front first: its name need not be typed.
    const open = [...room.open].sort((a, b) => Number(b === room.current) - Number(a === room.current));
    const inOpen = places.flatMap(({ place, called, about }) =>
      open
        .filter(({ name }) => words.every((w) => plain(`${called} ${name}`).includes(w)) && words.some((w) => plain(called).includes(w)))
        .map((project): Found => ({ key: `${place}-${project.id}`, project, place, name: called, about: `${project.name} · ${about}` })),
    );
    return [...projects, ...tabs, ...inOpen];
  });

  const active = $derived(found[at]);

  $effect(() => list?.children[at]?.scrollIntoView({ block: "nearest" }));

  function choose(one: Found | undefined) {
    if (!one) return;
    close();
    if (one.place === "changes") return room.toChanges(one.project.id);
    if (one.place === "table") return room.toTables(one.project.id);
    room.show(one.project.id);
    if (one.tab) room.openTab(one.project, one.tab);
  }

  function keys(e: KeyboardEvent) {
    const by = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (by && found.length) {
      e.preventDefault();
      at = (at + by + found.length) % found.length;
    } else if (e.key === "Enter") {
      e.preventDefault();
      choose(active);
    }
  }

  const openDialog = (dialog: HTMLDialogElement) => dialog.showModal();
</script>

<!-- A click on the dark part around the box closes it; Escape does the same. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog {@attach openDialog} onclose={close} onclick={(e) => e.target === e.currentTarget && close()} aria-label={W.quick.title}>
  <div class="box">
    <input
      type="text"
      role="combobox"
      aria-label={W.quick.search}
      aria-expanded="true"
      aria-controls="found"
      aria-activedescendant={active && `found-${active.key}`}
      placeholder={W.quick.hint}
      autocomplete="off"
      spellcheck="false"
      bind:value={typed}
      oninput={() => (at = 0)}
      onkeydown={keys}
    />
    <ul id="found" role="listbox" aria-label={W.quick.found} bind:this={list}>
      {#each found as one, i (one.key)}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <li id={`found-${one.key}`} data-found={one.key} role="option" aria-selected={i === at} onclick={() => choose(one)}>
          <span>{#if one.sign}<Sign name={one.sign} size={14} />{/if} {one.name}</span>
          <small title={one.about}>{one.about}</small>
        </li>
      {/each}
    </ul>
    {#if !found.length}<p>{all.length ? W.quick.nothing : W.quick.noProjects}</p>{/if}
  </div>
</dialog>

<style>
  dialog {
    width: min(620px, calc(100vw - 40px));
    margin: 70px auto auto;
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
  input {
    padding: 13px 16px;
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
    max-height: 50vh;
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
    /* In "2026" its ground and the one for the mouse are two near greys. */
    box-shadow: inset 3px 0 var(--accent);
  }
  li:hover:not([aria-selected="true"]) {
    background: var(--hover);
  }
  small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--soft);
  }
  [aria-selected="true"] small {
    color: inherit;
  }
  p {
    margin: 0;
    padding: 6px 16px 16px;
    color: var(--soft);
  }
</style>
