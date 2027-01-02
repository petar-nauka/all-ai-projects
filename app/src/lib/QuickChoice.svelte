<script lang="ts">
  import { tick } from "svelte";
  import Sign, { type SignName } from "../../../theme/signs/Sign.svelte";
  import { COMMANDS } from "../../../panels/keys/src/commands";
  import { inForce } from "../../../panels/keys/src/force.svelte";
  import { K } from "./copies/words";
  import { programAndAccount, type Project } from "./desk";
  import { search } from "../../../portable/help.ts";
  import { questions } from "./help";
  import { G } from "./helpWords";
  import { markWords } from "./marks";
  import { FOUND_PAGES, nameOfPage, Q } from "./pageNames";
  import { signOfProgram } from "./programs";
  import { room, type Tab } from "./room.svelte";
  import { W } from "./words";

  let { close }: { close: () => void } = $props();

  let typed = $state("");
  let at = $state(0);
  let list = $state<HTMLElement>();

  const plain = (s: string) => s.toLocaleLowerCase("bg");
  const all = room.groups.flatMap((g) => room.inGroup(g));
  /** What an open project has beside its sessions, and what is said of it. `also`: other words for it. */
  const places = $derived([
    { place: "changes", called: W.quick.changes, about: W.quick.changesAbout, also: "", go: (p: Project) => room.toChanges(p.id) },
    { place: "table", called: W.quick.table, about: W.quick.tableAbout, also: "", go: (p: Project) => room.toTables(p.id) },
    { place: "new", called: W.quick.fresh, about: W.quick.freshAbout, also: W.quick.freshAlso, go: fresh },
    { place: "tasks", called: W.quick.tasks, about: W.quick.tasksAbout, also: W.quick.tasksAlso, go: toTasks },
    { place: "settings", called: W.quick.settings, about: W.quick.settingsAbout, also: W.quick.settingsAlso, go: (p: Project) => room.toSettings(p.id) },
    { place: "versions", called: nameOfPage("versions"), about: W.quick.versionsAbout, also: W.quick.versionsAlso, go: (p: Project) => room.toVersions(p.id) },
    { place: "copies", called: nameOfPage("copies"), about: K.quickAbout, also: K.quickAlso, go: (p: Project) => room.toCopies(p.id) },
    { place: "helpers", called: nameOfPage("helpers"), about: W.quick.helpersAbout, also: W.quick.helpersAlso, go: (p: Project) => room.toHelpers(p.id) },
  ]);
  /** Found elsewhere here: as a page, or in a project. */
  const ELSEWHERE = ["window.overview", "window.secrets", "window.changes", "window.quick", "sessions.new"];
  /** Those that are heard wherever the keyboard is, and without a project only the ones of the window. */
  const commands = COMMANDS.filter(({ id, where }) =>
    typeof where === "string" && !ELSEWHERE.includes(id) && !/\.\d$/.test(id) && (room.current || /^(window|tabs)\./.test(id)),
  );
  /** A project, a tab of its row, which is a session that is not closed or a plain terminal, one of the
   * places of an open project, a page, or a command. */
  type Found = { key: string; go: () => void; sign?: SignName; name: string; about: string };

  async function fresh(project: Project) {
    room.show(project.id);
    room.problem = await room.begin(project);
  }
  function toTasks(project: Project) {
    room.show(project.id);
    room.showTasks(project.id);
  }
  function toTab(project: Project, tab: Tab) {
    room.show(project.id);
    room.openTab(project, tab);
  }

  const found = $derived.by<Found[]>(() => {
    const words = plain(typed).split(/\s+/).filter(Boolean);
    // Found by its name before one whose folder alone has the words: a digit is in many paths.
    const named = (p: Project) => Number(words.every((w) => plain(`${p.name} ${p.group}`).includes(w)));
    const projects = all
      .filter((p) => words.every((w) => plain(`${p.name} ${p.group} ${p.folder}`).includes(w)))
      .sort((a, b) => named(b) - named(a))
      .map((project) => {
        const { id, name, group, folder } = project;
        return { key: `project-${id}`, go: () => room.show(id), name, about: `${group ? `${group} · ` : ""}${folder}` };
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
          return { key: tab.place, go: () => toTab(project, tab), sign: signOfProgram(s?.program ?? "PowerShell"), name: tab.name, about: about.filter(Boolean).join(" · ") };
        }),
    );
    // The project in front first: its name need not be typed.
    const open = [...room.open].sort((a, b) => Number(b === room.current) - Number(a === room.current));
    const inOpen = places.flatMap(({ place, called, about, also, go }) =>
      open
        .filter(({ id, name }) =>
          (place !== "tasks" || !room.noTasks(id)) &&
          words.every((w) => plain(`${called} ${also} ${name}`).includes(w)) && words.some((w) => plain(`${called} ${also}`).includes(w)))
        .map((project): Found => ({ key: `${place}-${project.id}`, go: () => go(project), name: called, about: `${project.name} · ${about}` })),
    );
    // By its name before by another word for it.
    const pages = FOUND_PAGES
      .filter((page) => (page !== "ending" && page !== "start-day") || room.projects.length)
      .map((page) => ({ page, name: nameOfPage(page) }))
      .filter(({ page, name }) => words.every((w) => plain(`${name} ${Q.also[page]}`).includes(w)))
      .sort((a, b) => Number(plain(b.name).includes(words[0]!)) - Number(plain(a.name).includes(words[0]!)))
      .map(({ page, name }): Found => ({ key: `page-${page}`, go: () => room.toPage(page), name, about: Q.about[page] }));
    const byCommand = commands
      .filter((c) => words.every((w) => plain(c.words).includes(w)))
      .map((c): Found => ({ key: `command-${c.id}`, go: () => command(c.id), name: c.words, about: [c.group, inForce.keys.shown(c.id)].filter(Boolean).join(" · ") }));
    const asked = search(questions(), words.join(" "), true).slice(0, 5)
      .map(({ id, title }): Found => ({ key: `help-${id}`, go: () => room.toHelp(id), name: title, about: G.title }));
    return [...projects, ...tabs, ...inOpen, ...pages, ...byCommand, ...asked];
  });

  const active = $derived(found[at]);

  $effect(() => list?.children[at]?.scrollIntoView({ block: "nearest" }));

  function choose(one: Found | undefined) {
    if (!one) return;
    close();
    one.go();
  }

  /** When this box is gone: until then no key goes past it. */
  const command = (id: string) => void tick().then(() => inForce.press(id));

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
    {#if !found.length}<p>{all.length || typed.trim() ? W.quick.nothing : W.quick.noProjects}</p>{/if}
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
