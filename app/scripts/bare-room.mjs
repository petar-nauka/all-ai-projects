// `lib/room.svelte.ts` without the panels, for the tests that ask only the room.
const none = (...names) => names.map((name) => `export const ${name} = () => {};`).join("\n");
const nothingOpen = "export const conversations = async () => []; export const closeConversation = async () => {}; export const forgetConversation = async () => {}; export const keepConversations = async () => {};";
/** The room itself, over panels that do nothing. */
export const bareRoom = {
  "": {
    "../../../panels/secret-use/src": 'export const secretUses = { get now() { return globalThis.deskGiven.uses; } }; export const andWords = (names) => names.join(" и "); export const helperWords = { stopWithIt: "HELPERS", works: (session, model) => `${session}: ${model}`, worksForYou: (model) => `HIS: ${model}` }; export const ownOf = () => ({ take() {} });',
    "../../../panels/files/src": `${none("Editor", "FileTree", "forTerminal")} export class ProjectFiles {}`,
    "../../../panels/parcel/src": none("asTrouble", "draftsGo", "unsavedWords"),
    "../../../panels/tasks/src/tasks.svelte": `export const tasks = {}; ${none("begin", "placeOf", "showAnswer", "showProposal", "showTask")}`,
    "../../../panels/claude/src/bridge": none("stop"),
    "../../../panels/codex/src/bridge": none("stop"),
    "../../../panels/opencode/src/bridge": none("stop"),
    "../../../panels/order/src": none("moved"),
    "../../../panels/keys/src/late": none("fromHere"),
    "./look.svelte": "export const sizes = {};",
    "./tasks": none("begin", "showTask", "tasks", "troubleWords", "unapproved"),
    "./tables": none("keepTables"),
    "desk-overview-panel": none("showWaiting"),
    "desk-claude-panel": `${none("handOver", "takeBack", "watchConversations")} ${nothingOpen}`,
    "desk-codex-panel": `${none("watchConversations")} ${nothingOpen}`,
    "desk-opencode-panel": `${none("watchConversations")} ${nothingOpen}`,
    "desk-terminal-panel": none("closeTerminal", "forget", "forgetPictures", "keepTerminals", "pasteInto", "terminalAt"),
  },
};
