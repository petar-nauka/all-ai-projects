<!-- Two made-up sessions that ask for made-up secrets, a place that plays a terminal, and the page of
  the uses. Above: what the sessions do. The question comes over the terminal, as in the window. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { formsSwitch } from "../../../files/trial/forms";
  import { lookSwitch } from "../../../terminal/trial/src/look";
  import { SecretQuestions, SecretUsesPage, ServersPage } from "../../src";

  type Seen = { got: { number: number; session: string; code: number | null; text: string }[]; runs: boolean[]; copied: string | null; busy: boolean };
  const WHAT = {
    usual: "обикновена команда",
    file: "команда с файл, който току-що е променен",
    two: "две тайни наведнъж",
    eachTime: "тайна, за която се пита всеки път",
    mixed: "адрес с буква от друга азбука",
    long: "дълга команда",
    code: "код за PowerShell",
    works: "команда, която работи, докато я спреш",
    fails: "команда, която свършва с грешка",
    broken: "програма, която Windows не пуска",
    missing: "тайна, която я няма",
    list: "само списъка на тайните",
  };

  let now = $state.raw<Seen>();
  let page = $state<"terminal" | "uses" | "servers">("terminal");
  let which = $state(0);
  let what = $state<keyof typeof WHAT>("usual");
  let problem = $state("");
  let corner = $state<ReturnType<typeof SecretQuestions>>();
  /** Plays the question before the window closes. */
  let box = $state(false);
  const look = async () => (now = await invoke<Seen>("seen"));
  const play = (name: string, how: Record<string, unknown> = {}) => {
    problem = "";
    return invoke(name, how).then(look, (why) => (problem = String(why)));
  };
  onMount(() => {
    void look();
    const timer = setInterval(look, 200);
    return () => clearInterval(timer);
  });
</script>

<div class="window">
  <div class="switches" {@attach (at) => (lookSwitch(at), formsSwitch(at))}>
    <label>
      Отпред
      <select id="page" bind:value={page}><option value="terminal">терминалът</option><option value="uses">ползването на тайните</option><option value="servers">MCP сървърите</option></select>
    </label>
  </div>
  <div class="switches" id="place">
    <label>
      Сесия
      <select id="session" bind:value={which}><option value={0}>Каталог (Магазин)</option><option value={1}>Новини (Сайт на списанието)</option></select>
    </label>
    <label>
      Иска
      <select id="what" bind:value={what}>{#each Object.entries(WHAT) as [name, words] (name)}<option value={name}>{words}</option>{/each}</select>
    </label>
    <button type="button" data-control="main" id="ask" onclick={() => play("session_asks", { which, what })}>Нека поиска</button>
    <button type="button" data-control="quiet" id="give-up" onclick={() => play("session_gives_up", { which })}>Нека се откаже</button>
    <button type="button" data-control="quiet" id="writes" onclick={() => play("session_writes", { which })}>Нека промени check.mjs</button>
    <label><input type="checkbox" id="runs" checked={now?.runs[which]} onchange={(e) => play("session_runs", { which, on: e.currentTarget.checked })} /> Сесията работи</label>
    <button type="button" data-control="quiet" id="again" onclick={() => play("session_starts_again", { which })}>Нека тръгне пак</button>
    <button type="button" data-control="quiet" id="closes" onclick={() => (box = true)}>Затвори прозореца</button>
    <button type="button" data-control="quiet" id="reach" onclick={() => corner?.reach()}>Клавиатурата при въпроса</button>
    {#if problem}<p id="problem">{problem}</p>{/if}
  </div>
  <main>
    {#if page === "terminal"}
      <div class="terminal">
        <pre id="got">{#each now?.got ?? [] as one (one.number)}<span data-got={one.number} data-code={one.code}>{one.session}: {one.code === null ? "чака…" : `код ${one.code}\n${one.text}`}{"\n"}</span>{/each}</pre>
        <textarea id="terminal" aria-label="Тук пишеш, както в терминал" placeholder="Тук пишеш, както в терминал" spellcheck="false" autocomplete="off"></textarea>
      </div>
    {:else if page === "servers"}
      <ServersPage back={{ words: "← Терминалът", go: () => (page = "terminal") }} />
    {:else}
      <SecretUsesPage sessions={[{ id: 1, name: "Магазин · Каталог" }, { id: 2, name: "Магазин · PowerShell" }]} tells={async (id) => (id === 1 ? 'Keys you can use but not see; try first: `desk-secret help`\n- "n8n"' : null)} />
    {/if}
    <SecretQuestions bind:this={corner} only={page !== "terminal" ? "questions" : undefined} />
  </main>
  <div class="switches" id="clipboard">
    <p>Копираното тук е наужким и не пипа твоето. В него сега: <code id="copied">{now?.copied ?? "нищо"}</code></p>
    <label><input type="checkbox" id="busy" checked={now?.busy} onchange={(e) => play("hold", { on: e.currentTarget.checked })} /> Друга програма го държи</label>
  </div>
</div>

{#if box}
  <dialog {@attach (d) => d.showModal()} onclose={() => (box = false)} aria-label="Да се затвори ли прозорецът?">
    <p>Да се затвори ли прозорецът? Тук нищо не се затваря.</p>
    <form method="dialog"><button data-control="main" id="stay">Остани</button></form>
  </dialog>
{/if}

<style>
  .window {
    display: grid;
    grid-template-rows: auto auto minmax(0, 1fr) auto;
    height: 100%;
  }

  .switches {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 12px;
    padding: 8px 16px;
    border-bottom: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    font-size: 13px;
  }

  #place,
  #clipboard {
    background: var(--card, light-dark(#ffffff, #1f1f1f));
  }

  #clipboard {
    border-top: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    border-bottom: 0;
  }

  main {
    position: relative;
    min-height: 0;
  }

  .terminal {
    display: grid;
    grid-template-rows: minmax(0, 1fr) 7em;
    height: 100%;
    padding: 8px 12px;
    font: 13px/1.5 Consolas, monospace;
  }

  pre {
    margin: 0;
    overflow: auto;
    font: inherit;
    white-space: pre-wrap;
  }

  textarea {
    resize: none;
    border: 1px solid var(--field-line, light-dark(#cecece, #3c3c3c));
    background: var(--field, light-dark(#ffffff, #313131));
    color: inherit;
    font: inherit;
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }
</style>
