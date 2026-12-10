/** Whether the Christmas look is on: Dec 1 through Jan 6, local time, every year. */
export function isChristmas(now: Date): boolean {
  return now.getMonth() === 11 || (now.getMonth() === 0 && now.getDate() <= 6);
}
