<!-- Words of the program drawn as formatted text. The links and the buttons of the code are here; a link
  goes to the panel, which asks before it opens one. -->
<script lang="ts">
  import { copyBy, copyWritten } from "./copy";
  import { codeOf, Paper } from "./paper";
  import { passages } from "./quote";

  let { text, over = true, link }: { text: string; over?: boolean; link: (address: string) => void } = $props();
  let paper: Paper | undefined;

  function draw(node: HTMLElement) {
    const mine = (paper = new Paper(node));
    passages.set(node, (selected) => mine.passage(selected));
    $effect(() => mine.show(text, over));
    return () => {
      mine.stop();
      if (paper === mine) paper = undefined;
    };
  }

  function used(e: Event) {
    const target = e.target as Element;
    if (e instanceof KeyboardEvent && e.key !== "Enter") return;
    const pressed = target.closest<HTMLElement>("[data-link]");
    if (pressed) {
      e.preventDefault();
      link(pressed.dataset.link ?? "");
    } else if (e.type === "click") {
      const button = target.closest<HTMLElement>("[data-do=copy-code]");
      if (button) copyBy(button, codeOf(button));
    }
  }
</script>

<!-- The clicks and the keys are those of the links and the buttons inside. -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="page" onclick={used} onkeydown={used} oncopy={(e) => copyWritten(e, text, paper)} {@attach draw}></div>

<style>
  .page {
    line-height: var(--f-talk-lines, 1.55);
    overflow-wrap: break-word;
  }

  .page :global {
    > :first-child {
      margin-top: 0;
    }

    > :last-child {
      margin-bottom: 0;
    }

    h1,
    h2,
    h3,
    h4,
    h5,
    h6 {
      margin: 1em 0 var(--f-talk-heading-under, 0.35em);
      color: var(--f-talk-heading-ink, inherit);
      font-family: var(--f-talk-heading-family, inherit);
      font-size: 1em;
      font-weight: var(--f-talk-heading-weight, bold);
      line-height: 1.3;
    }

    h1 {
      font-size: var(--f-talk-heading-1, 1.35em);
    }

    h2 {
      font-size: var(--f-talk-heading-2, 1.2em);
    }

    h3 {
      font-size: var(--f-talk-heading-3, 1.08em);
    }

    p,
    ul,
    ol,
    table,
    .code,
    blockquote {
      margin: 0 0 0.65em;
    }

    /* A new line inside a paragraph is one here too. */
    p {
      white-space: pre-line;
    }

    ul,
    ol {
      padding-left: 1.7em;
    }

    ul {
      padding-left: var(--f-talk-list-pad, 1.7em);
      /* With no value of a look: as the browser draws each level. */
      list-style-type: var(--f-talk-bullet, revert);
    }

    li + li {
      margin-top: var(--f-talk-list-gap, 0);
    }

    li > ul,
    li > ol,
    li > p,
    li > .code {
      margin: 0.15em 0 0.3em;
    }

    li::marker {
      color: var(--soft, light-dark(#59626e, #a3acb8));
    }

    ul > li::marker {
      color: var(--f-talk-bullet-ink, var(--soft, light-dark(#59626e, #a3acb8)));
    }

    [data-link] {
      color: var(--accent, light-dark(#0b6b55, #83dcbd));
      text-decoration: underline;
      cursor: pointer;
    }

    .picture {
      padding: 1px 8px;
      border: 1px dashed var(--line, light-dark(#d9dde3, #343a43));
      border-radius: 6px;
      color: var(--soft, light-dark(#59626e, #a3acb8));
    }

    .sign {
      border-radius: 3px;
      background: var(--chosen, light-dark(#dff2ea, #21392f));
      color: var(--bad, light-dark(#b3261e, #ff9a90));
      font: 0.87em "Cascadia Mono", Consolas, monospace;
    }

    code {
      padding: var(--f-talk-word-pad, 1px 4px);
      border-radius: var(--f-talk-word-corner, 4px);
      background: var(--f-talk-word-ground, var(--page, light-dark(#f4f5f7, #17191d)));
      box-shadow: var(--f-talk-word-shadow, none);
      font: 0.87em "Cascadia Mono", Consolas, monospace;
    }

    .code {
      border: var(--f-talk-code-line, 1px solid var(--line, light-dark(#d9dde3, #343a43)));
      border-inline: var(--f-talk-code-sides, var(--f-talk-code-line, 1px solid var(--line, light-dark(#d9dde3, #343a43))));
      border-radius: var(--f-talk-code-corner, 8px);
      corner-shape: var(--f-talk-curve, round);
      background: var(--f-talk-code-ground, var(--page, light-dark(#f4f5f7, #17191d)));
      overflow: var(--f-talk-code-clip, visible);
      white-space: normal;
    }

    .bar {
      --control-ink: var(--soft, light-dark(#59626e, #a3acb8));
      --control-edge: transparent;
      display: flex;
      align-items: center;
      justify-content: space-between;
      padding: var(--f-talk-bar-pad, 2px 4px 2px 12px);
      border-bottom: var(--f-talk-bar-line, 1px solid var(--line, light-dark(#d9dde3, #343a43)));
      color: var(--soft, light-dark(#59626e, #a3acb8));
      font-size: 0.87em;
      user-select: none;
    }

    .bar > :first-child {
      font-family: var(--f-talk-bar-family, inherit);
      font-style: var(--f-talk-bar-style, inherit);
    }

    pre {
      margin: 0;
      padding: var(--f-talk-code-pad, 8px 12px);
      overflow-x: auto;
      font: 0.87em/1.5 "Cascadia Mono", Consolas, monospace;
    }

    pre code {
      padding: 0;
      background: none;
      box-shadow: none;
      font: inherit;
      overflow-wrap: normal;
    }

    blockquote {
      padding-left: 14px;
      border-left: 3px solid var(--line, light-dark(#d9dde3, #343a43));
      color: var(--soft, light-dark(#59626e, #a3acb8));
    }

    table {
      display: block;
      width: max-content;
      max-width: 100%;
      overflow-x: auto;
      border-collapse: collapse;
    }

    th,
    td {
      padding: 4px 10px;
      border: 1px solid var(--line, light-dark(#d9dde3, #343a43));
      white-space: normal;
    }

    th {
      background: var(--f-talk-word-ground, var(--page, light-dark(#f4f5f7, #17191d)));
    }

    hr {
      margin: 0.9em 0;
      border: 0;
      border-top: 1px solid var(--line, light-dark(#d9dde3, #343a43));
    }
  }
</style>
