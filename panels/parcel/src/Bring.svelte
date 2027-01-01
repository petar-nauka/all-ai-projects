<!-- „Вземи проект“, and with `only` „Провери копието“: the file is read whole first, then he says
  where it goes and what is taken. -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { bring, check, choose, close as end, compare, replacedBefore, type Checked, type Finished, type Target, type Take, type Trouble, type View } from "./bridge";
  import Before from "./Before.svelte";
  import Came from "./Came.svelte";
  import { didOf } from "./choices";
  import Differences from "./Differences.svelte";
  import Frame from "./Frame.svelte";
  import LeftOut from "./LeftOut.svelte";
  import Progress from "./Progress.svelte";
  import ResumedPage from "./Resumed.svelte";
  import Told from "./Told.svelte";
  import { accountWords, alikeWords, asTrouble, comeWords, commonWords, knownWords, newWords, openWords, RECORDS, PAID, TALKS, W, wholeWords } from "./words";
  import { Work } from "./work.svelte";

  type Props = {
    /** Only checks: the bringing is offered after it. */
    only?: boolean;
    /** Before something is looked for in a project of the list: the window writes and lets go what it
     * holds of the project. No: he keeps it as it is, and nothing has changed. */
    before?: (project: number) => Promise<boolean>;
    /** The project whose name is said is being changed now. Nothing: it is over. */
    changes?: (name: string | null) => void;
    /** Something came in: the window reads its projects again. */
    came: (project: number) => void;
    /** He wants to see the project. */
    open: (project: number) => void;
    close: () => void;
  };
  let { only = false, before, changes, came, open, close }: Props = $props();

  const work = new Work("bring");
  type Step = "file" | "checking" | "locked" | "checked" | "comparing" | "choices" | "bringing" | "done" | "waits";
  let step = $state<Step>("file");
  // svelte-ignore state_referenced_locally
  let checks = $state(only);
  let file = $state("");
  let password = $state("");
  let whole = $state.raw<Checked>();
  let view = $state.raw<View>();
  let takes = $state.raw<(Take | null)[]>([]);
  /** For each account that is not here: with which one its sessions go on. Empty: they wait. */
  let accounts = $state<string[]>([]);
  let told = $state.raw<Finished>();
  let late = $state(false);
  let trouble = $state.raw<Trouble>();
  /** Something was replaced some earlier time and is still kept. */
  let earlier = $state(false);
  /** The window asks him something of its own. */
  let asks = false;
  /** Where he wanted to put it, for another try. */
  let target = $state.raw<Target>(null);

  /** Where a file that is whole can go from here. */
  type Next = { way: "taken" | "lost" | "known" | "alike" | "new"; number: number };
  const next = $derived.by((): Next => {
    if (trouble?.kind === "taken" && trouble.project) return { way: "taken", number: trouble.project.number };
    if (trouble?.kind === "noFolder" && target) return { way: "lost", number: target.number };
    // After a refusal the same question is asked again.
    if (trouble && target) return { way: "known", number: target.number };
    if (whole?.known) return { way: "known", number: whole.known.number };
    if (whole?.alike && !trouble) return { way: "alike", number: whole.alike.number };
    return { way: "new", number: 0 };
  });
  const undecided = $derived(takes.filter((take) => !take).length);
  const title = $derived(checks ? W.checkTitle : W.bringTitle);
  const fails = (back: Step) => (why: unknown) => {
    trouble = asTrouble(why);
    step = back;
  };

  // Whatever closes the page, the key of the file does not stay in Rust.
  onMount(() => {
    // Without an answer the page is as it was before there was such a line.
    replacedBefore().then((there) => (earlier = there), () => {});
    return () => {
      changes?.(null);
      void end("bring");
    };
  });

  async function pick() {
    trouble = undefined;
    try {
      const chosen = await choose();
      if (!chosen) return;
      file = chosen.name;
      [whole, view, password] = [undefined, undefined, ""];
      await look(null);
    } catch (why) {
      fails("file")(why);
    }
  }

  async function look(given: string | null) {
    trouble = undefined;
    step = "checking";
    try {
      whole = await work.run((tell) => check(given, tell));
      password = "";
      step = "checked";
    } catch (why) {
      const { kind } = asTrouble(why);
      const asks = kind === "locked" || kind === "wrongPassword" || (given !== null && kind === "stopped");
      fails(asks ? "locked" : "file")(why);
      // That it is locked is no fault.
      if (kind === "locked") trouble = undefined;
    }
  }

  async function differ(to: Target) {
    if (asks) return;
    trouble = undefined;
    target = to;
    asks = true;
    try {
      if (to && before && !(await before(to.number))) return;
      step = "comparing";
      const found = await work.run((tell) => compare(to, tell));
      if (!found) return void (step = "checked");
      view = found;
      takes = found.differences.map((line) => line.take);
      accounts = found.accounts.map(() => "");
      step = "choices";
    } catch (why) {
      fails("checked")(why);
    } finally {
      asks = false;
    }
  }

  async function take() {
    if (!view || work.runs) return;
    trouble = undefined;
    step = "bringing";
    const given = view.accounts.map(({ program, name }, at) => ({ program, name, id: accounts[at] || null }));
    try {
      told = await work.run((tell) => bring(takes, given, tell));
      late = work.stops;
      step = "done";
      came(told.project);
    } catch (why) {
      fails("choices")(why);
    }
  }

  /** „Същият е“ was a mistake: the question is asked again. */
  function back() {
    trouble = undefined;
    target = null;
    step = "checked";
  }

  $effect(() => changes?.(step === "bringing" ? (view?.project?.name ?? whole?.name ?? null) : null));

  const act = () => {
    if (step === "file") void pick();
    if (step === "locked" && password) void look(password);
    // Between two that look like strangers no key takes anything.
    if (step === "choices" && !undecided && !view?.strangers) void take();
  };
  const leave = () => {
    if (step === "checking" || step === "comparing") work.stop();
    // While the project changes the way out is „Спри“.
    else if (step !== "bringing") close();
  };
  $effect(() => {
    void takes;
    untrack(() => step === "choices" && trouble?.kind !== "unfinished" && (trouble = undefined));
  });
</script>

{#snippet main(name: string, words: string, press: () => void)}
  <button type="button" data-control="main" data-do={name} onclick={press}>{words}</button>
{/snippet}
{#snippet quiet(name: string, words: string, press: () => void)}
  <button type="button" data-control="quiet" data-do={name} onclick={press}>{words}</button>
{/snippet}

{#if step === "waits"}
  <ResumedPage again ready={(project) => (project !== undefined && came(project), close())} />
{:else}
  <Frame name={checks ? "check" : "bring"} {title} {step} wide={step === "choices" && !!view?.differences.length} problem={trouble?.words} {leave} {act}>
    {#if step === "file"}
      <p>{checks ? W.checkIntro : W.bringIntro}</p>
      {#if !checks}<Before there={earlier} />{/if}
    {:else}
      <p class="file" data-file>{file}</p>
    {/if}
    {#if step === "checking"}
      <Progress {work} words={W.checking} />
    {:else if step === "locked"}
      <label class="line">
        {W.password}
        <input type="password" data-field="password" data-first autocomplete="off" spellcheck="false" bind:value={password} />
      </label>
    {:else if step === "checked" && whole}
      <p data-whole><strong>{wholeWords(whole)}</strong> {W.nothingChanged}</p>
      {#if whole.newer}<p>{W.newer}</p>{/if}
      <LeftOut all={whole.leftOut} />
      {#if !checks && !trouble}
        <div class="next" data-next={next.way}>
          {#if whole.known}
            <p>{knownWords(whole.known.name)}</p>
          {:else if whole.alike}
            <p>{alikeWords(whole.alike.name)}</p>
          {:else}
            <p>{whole.hasFiles ? W.where : W.whereNoFiles}</p>
            {#if whole.hasFiles}<p class="soft">{W.whereHint}</p>{/if}
          {/if}
        </div>
      {:else if !checks && next.way === "lost"}
        <p class="next">{W.lostFolder}</p>
      {/if}
    {:else if step === "comparing"}
      <Progress {work} words={W.comparing} />
    {:else if step === "choices" && view && whole}
      {#if !view.project}
        <p data-new>{newWords(view)}<br /><span class="folder">{view.folder}</span></p>
      {:else if view.differences.length}
        {#if view.common && !view.common.known}
          <div class={{ strangers: view.strangers }} data-common={view.strangers ? "strangers" : "same"}>
            <p>{commonWords(view.common, view.strangers)}</p>
            {#if view.strangers}<p>{W.nothingChosen}</p>{/if}
            {#if view.common.other}<p class="soft" data-other-mark>{W.otherMark}</p>{/if}
          </div>
        {/if}
        <!-- The keyboard begins at the list, where Enter chooses nothing; between strangers at „Назад“. -->
        <div class="lines" tabindex="-1" data-first={view.strangers ? undefined : ""}>
          <Differences lines={view.differences} bind:takes />
        </div>
        <p class="soft">{W.replaced}</p>
      {:else}
        <p data-same>{W.noDifferences}</p>
      {/if}
      {#if !view.project || view.differences.length}
        {#each view.accounts as { program, name, paid, choices }, at (`${program} ${name}`)}
          <label class="line" data-account={name}>
            {accountWords(program, name)}
            <select bind:value={accounts[at]}>
              <option value="">{W.wait}</option>
              {#each choices as one (one.id)}<option value={one.id}>{one.name}</option>{/each}
            </select>
          </label>
          {#if paid}<p class="soft" data-paid>{PAID.about(name)}</p>{/if}
        {/each}
        {#if view.accounts.some(({ paid }, at) => !paid && !accounts[at])}<p class="soft">{W.waitHint}</p>{/if}
        {#if !view.keepsTexts}<p data-no-texts>{W.noTexts}</p>
        {:else if !whole.madeHere && whole.sessions}<p data-anew>{whole.records ? TALKS.anewOthers : view.project ? TALKS.anewHere : TALKS.anew}</p>{/if}
        {#if whole.records}<p data-records>{comeWords(whole.records)}</p><p class="note" data-trust>{RECORDS.trust}</p>{/if}
      {/if}
    {:else if step === "bringing"}
      <Progress {work} words={W.bringing} />
      <p class="soft">{W.bringingHint}</p>
    {:else if step === "done" && told}
      {#if late}<p data-late>{W.late}</p>{/if}
      <Told {told} />
      <Came did={didOf(view?.differences ?? [], takes, told.stayed)} />
    {/if}
    {#snippet ways()}
      {#if step === "file"}
        {@render main("choose", file ? W.otherFile : W.chooseFile, pick)}
        {#if !checks && !file}{@render quiet("check", W.onlyCheck, () => ((checks = true), void pick()))}{/if}
        {@render quiet("cancel", W.cancel, close)}
      {:else if step === "checking" || step === "comparing" || step === "bringing"}
        <button type="button" data-control="quiet" data-do="stop" disabled={work.stops} onclick={() => work.stop()}>{W.stop}</button>
      {:else if step === "locked"}
        <button type="submit" data-control="main" data-do="unlock" disabled={!password}>{W.unlock}</button>
        {@render quiet("choose", W.otherFile, pick)}
        {@render quiet("cancel", W.cancel, close)}
      {:else if step === "checked" && whole}
        {#if checks}
          {@render main("close", W.close, close)}
          {@render quiet("bring", W.bringIt, () => (checks = false))}
        {:else}
          {#if next.way === "taken"}
            {@render main("same", W.same, () => differ({ number: next.number, restore: false }))}
            {@render quiet("folder", W.otherFolder, () => differ(null))}
          {:else if next.way === "lost"}
            {@render main("again", W.again, () => differ({ number: next.number, restore: false }))}
            {#if whole.hasFiles}{@render quiet("restore", W.restore, () => differ({ number: next.number, restore: true }))}{/if}
          {:else if next.way === "known"}
            {@render main("differences", W.differences, () => differ({ number: next.number, restore: false }))}
          {:else if next.way === "alike"}
            {@render main("same", W.same, () => differ({ number: next.number, restore: false }))}
            {@render quiet("folder", W.apart, () => differ(null))}
          {:else}
            {@render main("folder", whole.hasFiles ? W.chooseFolder : W.pointFolder, () => differ(null))}
          {/if}
          {@render quiet("cancel", W.cancel, close)}
        {/if}
      {:else if step === "choices" && view}
        {#if view.project && !view.differences.length}
          {@render main("close", W.close, close)}
        {:else if trouble?.kind === "unfinished"}
          {@render main("waits", W.waiting, () => (step = "waits"))}
          {@render quiet("cancel", W.cancel, close)}
        {:else}
          {#if undecided}<p class="open" role="status" data-open>{openWords(undecided)}</p>{/if}
          {#if view.strangers}
            <button type="button" data-control="main" data-do="back" data-first onclick={back}>{W.back}</button>
            <button type="button" data-control="quiet" data-do="take" disabled={!!undecided} onclick={take}>{W.take}</button>
          {:else}
            <button type="submit" data-control="main" data-do="take" disabled={!!undecided}>{view.project ? W.take : W.takeNew}</button>
            {#if view.common && !view.common.known}{@render quiet("back", W.back, back)}{/if}
          {/if}
          {@render quiet("cancel", W.cancel, close)}
        {/if}
      {:else if step === "done" && told}
        {@render main("open", W.openProject, () => (told && open(told.project), close()))}
        {@render quiet("close", W.close, close)}
      {/if}
    {/snippet}
  </Frame>
{/if}

<style>
  p {
    margin: 0 0 8px;
    overflow-wrap: anywhere;
  }

  .file {
    color: var(--soft, light-dark(#616161, #9d9d9d));
  }

  .soft {
    color: var(--soft, light-dark(#616161, #9d9d9d));
    font-size: 0.93em;
  }

  .folder {
    font-weight: 600;
  }

  .next {
    margin-top: 14px;
  }

  .lines {
    outline: none;
  }

  .strangers {
    margin-bottom: 10px;
    padding: 8px 10px 0;
    box-shadow: inset 3px 0 var(--wait, light-dark(#895503, #cca700));
  }

  .open {
    flex-basis: 100%;
    margin: 0;
  }

  .line {
    display: flex;
    flex-direction: column;
    gap: 3px;
    margin: 0 0 8px;
  }

  input,
  select {
    width: min(320px, 100%);
    padding: 4px 8px;
    border: 1px solid var(--field-line, light-dark(#cecece, #3c3c3c));
    border-radius: var(--f-parcel-field-corner, 6px);
    corner-shape: var(--f-parcel-curve, round);
    background: var(--field, light-dark(#ffffff, #313131));
    color: var(--on-field, inherit);
    font: inherit;
  }

  input:focus-visible,
  select:focus-visible {
    outline: 2px solid var(--focus, light-dark(#005fb8, #0078d4));
    outline-offset: 1px;
  }
</style>
