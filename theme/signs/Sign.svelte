<!-- One sign by its name, at a size in pixels. It takes the colour of the text around it and
  says nothing to a screen reader: whoever shows it gives the name. -->
<script lang="ts" module>
  import accounts from "./accounts.svg?raw";
  import add from "./add.svg?raw";
  import again from "./again.svg?raw";
  import claudeCode from "./claude-code.svg?raw";
  import close from "./close.svg?raw";
  import closed from "./closed.svg?raw";
  import codex from "./codex.svg?raw";
  import copy from "./copy.svg?raw";
  import day from "./day.svg?raw";
  import down from "./down.svg?raw";
  import fold from "./fold.svg?raw";
  import help from "./help.svg?raw";
  import ideas from "./ideas.svg?raw";
  import lead from "./lead.svg?raw";
  import left from "./left.svg?raw";
  import login from "./login.svg?raw";
  import menu from "./menu.svg?raw";
  import messages from "./messages.svg?raw";
  import models from "./models.svg?raw";
  import more from "./more.svg?raw";
  import fresh from "./new.svg?raw";
  import newFile from "./new-file.svg?raw";
  import newFolder from "./new-folder.svg?raw";
  import opencode from "./opencode.svg?raw";
  import otherModel from "./other-model.svg?raw";
  import overview from "./overview.svg?raw";
  import preview from "./preview.svg?raw";
  import projects from "./projects.svg?raw";
  import right from "./right.svg?raw";
  import search from "./search.svg?raw";
  import secrets from "./secrets.svg?raw";
  import servers from "./servers.svg?raw";
  import settings from "./settings.svg?raw";
  import terminal from "./terminal.svg?raw";
  import together from "./together.svg?raw";

  const SIGNS = {
    "claude-code": claudeCode, codex, terminal, opencode, "other-model": otherModel,
    new: fresh, lead, login, menu, closed, left, right,
    close, add, fold, "new-file": newFile, "new-folder": newFolder, again, search, preview, copy,
    projects, overview, down, ideas, day, messages, accounts, models, secrets, servers, settings, help, more, together,
  };
  export type SignName = keyof typeof SIGNS;
</script>

<script lang="ts">
  let { name, size = 16 }: { name: SignName; size?: number } = $props();
</script>

<!-- Files of this folder, read when the program is built: nothing from outside comes here. -->
<span aria-hidden="true" data-sign={name} style:width="{size}px" style:height="{size}px">{@html SIGNS[name]}</span>

<style>
  span {
    display: inline-block;
    flex: none;
    vertical-align: middle;
    line-height: 0;
  }

  span :global(svg) {
    width: 100%;
    height: 100%;
  }
</style>
