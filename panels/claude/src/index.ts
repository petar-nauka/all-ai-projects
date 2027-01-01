export { default as ClaudePanel } from "./ClaudePanel.svelte";
/** What the window draws on a button that is a sign alone. */
export type { SignName, Signs } from "desk-talk/Sign.svelte";
export { addPicture, closeConversation, forgetConversation, keepConversations, nameFile, putInto } from "./talk.svelte";
/** What the head of a panel shows and does, for a window that hides it with `head={false}`. */
export { conversationAt, type Mark, type Said } from "./above.svelte";
/** For the window alone, when it opens a terminal for a conversation and when that terminal has ended. */
export { handOver, takeBack } from "./bridge";
/** How each open conversation stands, also those without a panel on the page. */
export { standing as conversations, type Standing } from "./bridge";
/** The same, told by itself: once at the beginning and after each change. */
export { watch as watchConversations } from "./bridge";
