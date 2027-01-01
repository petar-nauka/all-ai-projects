export { default as OpenCodePanel } from "./OpenCodePanel.svelte";
/** What the window draws on a button that is a sign alone. */
export type { SignName, Signs } from "desk-talk/Sign.svelte";
export { addPicture, closeConversation, forgetConversation, keepConversations, nameFile, putInto } from "./talk.svelte";
/** What the head of a panel shows and does, for a window that hides it with `head={false}`. */
export { conversationAt, type Mark, type Said } from "./above.svelte";
/** How each open conversation stands, also those without a panel on the page: once at the beginning and
 * after each change. */
export { standing as conversations, type Standing, watch as watchConversations } from "./bridge";
