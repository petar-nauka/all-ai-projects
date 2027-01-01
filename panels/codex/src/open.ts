/** Set by the window: opens a file of the project at a line. `path` is in the folder of the
 * project, with `/`; `whole` is the whole path; `line` and `last` are counted from 1. */
export type OpenFile = (file: { path: string; whole: string; line: number; last: number }) => void;
