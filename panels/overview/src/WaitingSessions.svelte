<!--
  For the left edge of the window: the sessions of all projects that need the person, and those that
  work. From the same picture as „Общ преглед“, so both say the same at the same moment. The window
  keeps whether „Работят“ is open. Until the picture has come, and with nothing to say, no room.
-->
<script lang="ts">
  import type { Where } from "./bridge";
  import { begin, picture } from "./picture.svelte";
  import SessionRows, { type ChipOf } from "./SessionRows.svelte";

  type Props = { go: (where: Where) => void; open: boolean; setOpen: (open: boolean) => void; chipOf?: ChipOf };
  let { go, open, setOpen, chipOf }: Props = $props();
  begin();
  const rows = $derived(picture.order.flatMap((key) => picture.rows.get(key) ?? []));
</script>

<SessionRows {rows} markOf={(session) => picture.marks.get(session)} {open} {setOpen} {go} {chipOf} />
