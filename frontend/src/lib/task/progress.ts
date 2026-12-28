import type { TaskTime } from '#lib/protocol/generated/TaskTime.js';

import { getLocale } from '#lib/paraglide/runtime.js';

/** Returns a time of the task in local time, such as `12:39:32`. The format follows the language of the app. */
export function taskTimeText({ unixMilliseconds }: TaskTime): string {
  return new Intl.DateTimeFormat(getLocale(), { timeStyle: 'medium' }).format(unixMilliseconds);
}
