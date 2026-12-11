// When the rail's tooltip should appear. The first one waits, so a pointer
// passing over the rail shows nothing. Once one is showing, or has just
// hidden, moving to the next tile shows its tooltip at once.

/** The wait before the first tooltip a pointer brings up. */
export const HOVER_DELAY = 350;
/** How long after a tooltip hides the next one still skips the wait. */
export const SKIP_WINDOW = 300;

export type TooltipState = {
  /** A tooltip is on screen now. */
  showing: boolean;
  /** When the last tooltip hid on its own, or null after a reset (leaving the rail, scroll, Esc, click, blur). */
  hiddenAt: number | null;
};

export function tooltipDelay(state: TooltipState, now: number, keyboard = false): number {
  if (keyboard || state.showing) return 0;
  if (state.hiddenAt !== null && now - state.hiddenAt < SKIP_WINDOW) return 0;
  return HOVER_DELAY;
}
