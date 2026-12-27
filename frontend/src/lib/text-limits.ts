/**
 * The `maxlength` of the pilot name, the registration, and the aircraft type.
 *
 * An IGC file contains at most 100 characters of each text (`MAX_TEXT_LENGTH` in
 * `updraft_core`). A longer text would be incomplete there.
 */
export const MAX_NAME_LENGTH = 100;

/** The `maxlength` of the competition ID. */
export const MAX_COMPETITION_ID_LENGTH = 10;

/** The `maxlength` of the name of a task. A longer name would need too many lines in the list of tasks. */
export const MAX_TASK_NAME_LENGTH = 50;
