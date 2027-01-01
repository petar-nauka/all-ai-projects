<!-- In place of the frame that every conversation has, for `pages.mjs`: only what this panel puts in it. -->
<script>
  let { head, own, last, notices, beside, menus, choices, rules, warns, below, talk, deaf } = $props();
  const menu = (is) => ({ is, most: 600, open() {}, close() {}, pick() {} });
</script>

{@render head()}
{#each talk.entries as entry, at (at)}{@render own(entry, () => {})}{/each}
{@render last()}
{@render notices(() => {})}
{#each talk.waiting as one (one.number)}{@render beside(one, () => {})}{/each}
{#each ["model", "effort", "who"] as is (is)}<section>{@render menus(menu(is))}</section>{/each}
{@render choices(menu(null))}
{@render rules(menu(null))}
{@render warns()}
{@render below(menu(null))}
{#if deaf}<p>{deaf.line} {deaf.add}</p>{/if}
